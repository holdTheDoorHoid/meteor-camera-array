//! L1 light meter controller firmware for the Raspberry Pi Pico 2 (RP2350).
//!
//! NOT RUN ON HARDWARE. It builds; nothing more is known. See the README's
//! "Firmware assumptions" and "Bench checks before trusting it".
//!
//! What it does:
//! * runs the RP2350 at 76.8 MHz (12 MHz crystal × 128 / 20) and outputs the
//!   converter's 7.68 MHz master clock on GP21 (PWM, system clock / 10), so
//!   every sample instant is tied to the Pico's crystal;
//! * configures the ADS1256 for 2,000 samples per second, input buffer on,
//!   gain 1, AIN0 against AINCOM, and self-calibrates it;
//! * on each falling edge of DRDY (GP20) an interrupt reads the 24-bit
//!   result with the RDATA command and numbers it;
//! * a PIO state machine measures, in 26 ns ticks, the time from each rising
//!   edge of the GPS pulse (GP22) to the next DRDY falling edge, in hardware,
//!   independent of interrupt delays;
//! * the main loop packs everything into framed packets (lm-proto) and sends
//!   them over USB serial, notices a stalled converter and re-initialises
//!   it, and feeds a 1 s watchdog. A panic or a hang ends in a watchdog
//!   reset, which the next start reports.

#![no_std]
#![no_main]

use core::cell::RefCell;

use critical_section::Mutex;
use embedded_hal::digital::{InputPin, OutputPin};
use embedded_hal::pwm::SetDutyCycle;
use embedded_hal::spi::SpiBus;
use fugit::{ExtU32, RateExtU32};
use rp235x_hal as hal;

use hal::clocks::{ClockSource, ClocksManager};
use hal::gpio::{
    bank0::{Gpio14, Gpio16, Gpio17, Gpio18, Gpio19, Gpio20},
    FunctionSioInput, FunctionSioOutput, FunctionSpi, Interrupt as GpioIrq, Pin, PullDown, PullUp,
};
use hal::pac::{self, interrupt};
use hal::pio::PIOExt;
use hal::pll::{common_configs::PLL_USB_48MHZ, setup_pll_blocking, PLLConfig};
use hal::xosc::setup_xosc_blocking;
use hal::Clock;

use lm_proto::ads1256 as ads;
use lm_proto::logic::{Controller, Ring, SampleClock};
use lm_proto::packet::{FaultCode, Hello, ResetCause};
use usb_device::{class_prelude::UsbBusAllocator, prelude::*};

/// Image definition the RP2350 boot ROM needs to start the program.
#[link_section = ".start_block"]
#[used]
pub static IMAGE_DEF: hal::block::ImageDef = hal::block::ImageDef::secure_exe();

/// Program information that `picotool info` can show.
#[link_section = ".bi_entries"]
#[used]
pub static PICOTOOL_ENTRIES: [hal::binary_info::EntryAddr; 3] = [
    hal::binary_info::rp_program_name!(c"lm-firmware (L1 light meter)"),
    hal::binary_info::rp_program_description!(c"ADS1256 at 2000 samples/s with GPS pulse capture, USB serial"),
    hal::binary_info::rp_cargo_version!(),
];

const XTAL_HZ: u32 = 12_000_000;
/// 12 MHz / 1 × 128 = 1536 MHz VCO; / 5 / 4 = 76.8 MHz.
const PLL_SYS_76M8: PLLConfig = PLLConfig {
    vco_freq: fugit::HertzU32::MHz(1536),
    refdiv: 1,
    post_div1: 5,
    post_div2: 4,
};
const FIRMWARE_VERSION: [u8; 3] = [0, 1, 0];
/// SPI clock asked for; the HAL picks the nearest rate at or below it
/// (76.8 MHz / 52 = 1.477 MHz). The converter allows up to 1.92 MHz.
const SPI_HZ: u32 = 1_500_000;
/// Cycles of busy-wait for t6 (50 converter clocks = 6.51 µs): 600 cycles at
/// 76.8 MHz = 7.8 µs.
const T6_CYCLES: u32 = 600;
/// Sample period in microseconds (for spotting missed edges).
const PERIOD_US: u32 = 500;
/// Declare the converter stalled after this long without DRDY.
const STALL_MS: u32 = 20;
const WATCHDOG_US: u32 = 1_000_000;
/// The on-board LED stays off: any light inside the head reaches the
/// photodiode (head-electronics.md 4.6). Set true only on the bench.
const BENCH_LED: bool = false;

type SpiPins = (
    Pin<Gpio19, FunctionSpi, PullDown>,
    Pin<Gpio16, FunctionSpi, PullDown>,
    Pin<Gpio18, FunctionSpi, PullDown>,
);
type AdcSpi = hal::Spi<hal::spi::Enabled, pac::SPI0, SpiPins, 8>;
type CsPin = Pin<Gpio17, FunctionSioOutput, PullDown>;
type DrdyPin = Pin<Gpio20, FunctionSioInput, PullUp>;
type ResetPin = Pin<Gpio14, FunctionSioOutput, PullDown>;
type Timer0 = hal::Timer<hal::timer::CopyableTimer0>;
type PpsRx = hal::pio::Rx<(pac::PIO0, hal::pio::SM0)>;

/// Events handed from the interrupt to the main loop.
#[derive(Clone, Copy)]
enum Ev {
    Sample { index: u64, raw: i32 },
    Lost { first: u64, count: u32 },
    Pps { index: u64, lead: u32 },
}

/// Everything the data-ready interrupt touches.
struct Shared {
    spi: AdcSpi,
    cs: CsPin,
    drdy: DrdyPin,
    pps_rx: PpsRx,
    timer: Timer0,
    clock: SampleClock,
    events: Ring<Ev, 1024>,
    /// Samples that could not be queued (main loop too slow).
    pending_lost: u32,
    pending_lost_first: u64,
    last_drdy_us: u32,
    running: bool,
}

static SHARED: Mutex<RefCell<Option<Shared>>> = Mutex::new(RefCell::new(None));

#[hal::entry]
fn main() -> ! {
    let Some(mut pac) = pac::Peripherals::take() else { halt() };

    // Why did we start? The boot ROM leaves the reason in the watchdog.
    let reset_cause = if pac.WATCHDOG.reason().read().timer().bit_is_set() {
        ResetCause::Watchdog
    } else if pac.WATCHDOG.reason().read().force().bit_is_set() {
        ResetCause::Other
    } else {
        ResetCause::PowerOn
    };
    // A start counter kept across watchdog resets (scratch0 survives them).
    let starts = pac.WATCHDOG.scratch0().read().bits().wrapping_add(1);
    pac.WATCHDOG.scratch0().write(|w| unsafe { w.bits(starts) });

    let mut watchdog = hal::Watchdog::new(pac.WATCHDOG);
    let Some(clocks) = setup_clocks(
        pac.XOSC,
        pac.CLOCKS,
        pac.PLL_SYS,
        pac.PLL_USB,
        &mut pac.RESETS,
        &mut watchdog,
    ) else {
        halt()
    };
    watchdog.pause_on_debug(true);
    watchdog.start(WATCHDOG_US.micros());

    // A random part for the boot id, so power cycles are told apart too.
    let rosc = hal::rosc::RingOscillator::new(pac.ROSC).initialize();
    let mut rnd: u32 = 0;
    for _ in 0..20 {
        rnd = (rnd << 1) | rosc.get_random_bit() as u32;
    }
    let boot_id = (starts << 20) ^ rnd ^ 0x5A5A_0000 | 1;

    let timer: Timer0 = hal::Timer::new_timer0(pac.TIMER0, &mut pac.RESETS, &clocks);
    let sio = hal::Sio::new(pac.SIO);
    let pins = hal::gpio::Pins::new(pac.IO_BANK0, pac.PADS_BANK0, sio.gpio_bank0, &mut pac.RESETS);

    if !BENCH_LED {
        let mut led = pins.gpio25.into_push_pull_output();
        let _ = led.set_low();
    }

    // Converter master clock: PWM slice 2, channel B on GP21, sys / 10.
    let mut pwm_slices = hal::pwm::Slices::new(pac.PWM, &mut pac.RESETS);
    let pwm = &mut pwm_slices.pwm2;
    pwm.set_div_int(1);
    pwm.set_top(9);
    pwm.enable();
    pwm.channel_b.output_to(pins.gpio21);
    let _ = pwm.channel_b.set_duty_cycle(5);

    // Converter control lines.
    let mut rst: ResetPin = pins.gpio14.into_push_pull_output();
    let mut sync = pins.gpio15.into_push_pull_output();
    let _ = rst.set_high();
    let _ = sync.set_high(); // SYNC/PDWN high = running
    let mut cs: CsPin = pins.gpio17.into_push_pull_output();
    let _ = cs.set_high();
    let mut drdy: DrdyPin = pins.gpio20.into_pull_up_input();
    let _pps_pin = pins.gpio22.into_pull_down_input();

    // SPI mode 1 (CPOL 0, CPHA 1): the converter takes DIN on the falling
    // SCLK edge and changes DOUT on the rising edge (SBAS288K p. 26).
    let spi_pins: SpiPins = (
        pins.gpio19.into_function::<FunctionSpi>(),
        pins.gpio16.into_function::<FunctionSpi>(),
        pins.gpio18.into_function::<FunctionSpi>(),
    );
    let mut spi: AdcSpi = hal::Spi::<_, _, _, 8>::new(pac.SPI0, spi_pins).init(
        &mut pac.RESETS,
        clocks.peripheral_clock.freq(),
        SPI_HZ.Hz(),
        embedded_hal::spi::MODE_1,
    );

    // Bring the converter up.
    let adc = adc_init(&mut spi, &mut cs, &mut rst, &mut drdy, &timer, &watchdog);

    // PIO: time from the pulse's rising edge to the next DRDY falling edge.
    let program = pio::pio_asm!(
        ".wrap_target",
        "    wait 0 pin 0",      // pulse low
        "    wait 1 pin 0",      // pulse rising edge: start counting
        "    mov x, ~null",      // x = 0xFFFFFFFF
        "hiwait:",
        "    jmp pin count",     // DRDY high: count until it falls
        "    jmp x-- hiwait",    // DRDY still low (previous sample being read)
        "count:",
        "    jmp x-- chk",       // 2 cycles per count in this loop
        "chk:",
        "    jmp pin count",
        "    mov isr, ~x",       // counts elapsed
        "    push noblock",
        ".wrap",
    );
    let (mut pio0, sm0, _, _, _) = pac.PIO0.split(&mut pac.RESETS);
    let Ok(installed) = pio0.install(&program.program) else { halt() };
    let (sm, pps_rx, _tx) = hal::pio::PIOBuilder::from_installed_program(installed)
        .in_pin_base(22) // PPS_L1
        .jmp_pin(20) // DRDY
        .clock_divisor_fixed_point(1, 0)
        .build(sm0);
    let _sm = sm.start();

    // USB serial.
    let usb_bus = UsbBusAllocator::new(hal::usb::UsbBus::new(
        pac.USB,
        pac.USB_DPRAM,
        clocks.usb_clock,
        true,
        &mut pac.RESETS,
    ));
    let mut serial = usbd_serial::SerialPort::new(&usb_bus);
    let builder = UsbDeviceBuilder::new(&usb_bus, UsbVidPid(0x2E8A, 0x000A));
    let builder = match builder.strings(&[StringDescriptors::default()
        .manufacturer("meteor-camera-array")
        .product("L1 light meter")
        .serial_number("L1")])
    {
        Ok(b) => b,
        Err(_) => halt(),
    };
    let mut usb_dev = builder.device_class(usbd_serial::USB_CLASS_CDC).build();

    // The packet logic shared with the simulator.
    let hello = Hello {
        firmware: FIRMWARE_VERSION,
        boot_id,
        reset_cause,
        rate_mhz: lm_proto::NOMINAL_RATE_MHZ,
        tick_hz: lm_proto::NOMINAL_TICK_HZ,
        adc_regs: adc.regs,
        clock_source: 0,
        measured_rate_mhz: 0,
    };
    let mut ctl: Controller<16384> = Controller::new(hello);
    if !adc.config_ok {
        ctl.fault(FaultCode::AdcConfigMismatch, u32::from_le_bytes(adc.regs));
    }
    if !adc.ready {
        ctl.on_adc_stalled(0);
    }

    // Hand the converter to the interrupt and start.
    let now = timer.get_counter_low();
    critical_section::with(|cs_| {
        SHARED.borrow(cs_).replace(Some(Shared {
            spi,
            cs,
            drdy,
            pps_rx,
            timer,
            clock: SampleClock::new(PERIOD_US),
            events: Ring::new(),
            pending_lost: 0,
            pending_lost_first: 0,
            last_drdy_us: now,
            running: true,
        }))
    });
    enable_drdy_irq(true);

    let t_start = timer.get_counter().ticks();
    let mut last_reinit_ms: u64 = 0;
    let mut rx = [0u8; 64];

    loop {
        usb_dev.poll(&mut [&mut serial]);
        // Anything the HUB sends is ignored (e.g. a modem manager probing).
        let _ = serial.read(&mut rx);

        // Events from the interrupt, a bounded number per loop.
        for _ in 0..128 {
            let ev = critical_section::with(|c| SHARED.borrow_ref_mut(c).as_mut().and_then(|s| s.events.pop()));
            match ev {
                Some(Ev::Sample { index, raw }) => ctl.on_sample(index, raw),
                Some(Ev::Lost { first, count }) => ctl.on_lost(first, count),
                Some(Ev::Pps { index, lead }) => ctl.on_pps(index, lead, true),
                None => break,
            }
        }

        let now_ms = (timer.get_counter().ticks() - t_start) / 1000;

        // Converter health.
        let since_ms = critical_section::with(|c| {
            SHARED
                .borrow_ref(c)
                .as_ref()
                .map(|s| timer.get_counter_low().wrapping_sub(s.last_drdy_us) / 1000)
                .unwrap_or(0)
        });
        if since_ms >= STALL_MS {
            ctl.on_adc_stalled(since_ms);
            if now_ms >= last_reinit_ms + 1000 {
                last_reinit_ms = now_ms;
                reinit_converter(&mut rst, &timer, &watchdog);
            }
        }

        ctl.tick(now_ms);

        // Send what USB will take now; never wait for it.
        if usb_dev.state() == UsbDeviceState::Configured {
            let data = ctl.tx().peek();
            if !data.is_empty() {
                if let Ok(n) = serial.write(data) {
                    ctl.tx().consume(n);
                }
            }
        }

        watchdog.feed();
    }
}

/// Same as rp235x-hal's `init_clocks_and_plls`, but with the system PLL at
/// 76.8 MHz instead of 150 MHz.
fn setup_clocks(
    xosc_dev: pac::XOSC,
    clocks_dev: pac::CLOCKS,
    pll_sys_dev: pac::PLL_SYS,
    pll_usb_dev: pac::PLL_USB,
    resets: &mut pac::RESETS,
    watchdog: &mut hal::Watchdog,
) -> Option<ClocksManager> {
    let xosc = setup_xosc_blocking(xosc_dev, XTAL_HZ.Hz()).ok()?;
    watchdog.enable_tick_generation((XTAL_HZ / 1_000_000) as u16);
    let mut clocks = ClocksManager::new(clocks_dev);
    let pll_sys = setup_pll_blocking(pll_sys_dev, xosc.operating_frequency(), PLL_SYS_76M8, &mut clocks, resets).ok()?;
    let pll_usb = setup_pll_blocking(pll_usb_dev, xosc.operating_frequency(), PLL_USB_48MHZ, &mut clocks, resets).ok()?;
    clocks.init_default(&xosc, &pll_sys, &pll_usb).ok()?;
    if clocks.system_clock.freq().to_Hz() != lm_proto::SYS_CLOCK_HZ {
        return None;
    }
    let _ = clocks.system_clock.get_freq();
    Some(clocks)
}

struct AdcState {
    regs: [u8; 4],
    config_ok: bool,
    ready: bool,
}

fn delay_us(timer: &Timer0, us: u32) {
    let t0 = timer.get_counter_low();
    while timer.get_counter_low().wrapping_sub(t0) < us {}
}

/// Wait for DRDY low, up to `ms` milliseconds.
fn wait_drdy(drdy: &mut DrdyPin, timer: &Timer0, ms: u32) -> bool {
    let t0 = timer.get_counter_low();
    while timer.get_counter_low().wrapping_sub(t0) < ms * 1000 {
        if drdy.is_low().unwrap_or(false) {
            return true;
        }
    }
    false
}

fn spi_cmd(spi: &mut AdcSpi, cs: &mut CsPin, bytes: &[u8], timer: &Timer0) {
    let _ = cs.set_low();
    let _ = spi.write(bytes);
    let _ = spi.flush();
    delay_us(timer, ads::clkin_periods_us(ads::T11_SYNC_CLKIN) + 1);
    let _ = cs.set_high();
}

/// Reset, configure and calibrate the converter (SBAS288K pp. 27, 30–34).
fn adc_init(
    spi: &mut AdcSpi,
    cs: &mut CsPin,
    rst: &mut ResetPin,
    drdy: &mut DrdyPin,
    timer: &Timer0,
    watchdog: &hal::Watchdog,
) -> AdcState {
    // External clock: 8192 CLKIN cycles (about 1.1 ms) before conversions
    // can start; give it 5 ms.
    delay_us(timer, 5_000);
    let _ = rst.set_low();
    delay_us(timer, 10); // t16 >= 4 CLKIN periods (0.52 µs)
    let _ = rst.set_high();
    // After reset the converter self-calibrates, then DRDY goes low.
    let mut ready = wait_drdy(drdy, timer, 100);
    watchdog.feed();
    spi_cmd(spi, cs, &[ads::CMD_SDATAC], timer);
    spi_cmd(spi, cs, &ads::config_write_sequence(), timer);
    // Read the four registers back.
    let mut regs = [0u8; 4];
    let _ = cs.set_low();
    let _ = spi.write(&ads::config_read_command());
    let _ = spi.flush();
    cortex_m::asm::delay(T6_CYCLES);
    let _ = spi.transfer_in_place(&mut regs);
    let _ = spi.flush();
    let _ = cs.set_high();
    let config_ok = ads::config_matches(regs);
    // Self-calibration: 2.0 ms at 2,000 samples/s; DRDY goes low when done.
    spi_cmd(spi, cs, &[ads::CMD_SELFCAL], timer);
    delay_us(timer, 100);
    ready &= wait_drdy(drdy, timer, 50);
    watchdog.feed();
    AdcState { regs, config_ok, ready }
}

/// Read one result: RDATA, wait t6, clock out 24 bits (SBAS288K p. 34).
#[inline(always)]
fn read_sample(spi: &mut AdcSpi, cs: &mut CsPin) -> i32 {
    let _ = cs.set_low();
    let _ = spi.write(&[ads::CMD_RDATA]);
    let _ = spi.flush();
    cortex_m::asm::delay(T6_CYCLES);
    let mut b = [0u8; 3];
    let _ = spi.transfer_in_place(&mut b);
    let _ = spi.flush();
    let _ = cs.set_high();
    ads::sample_from_be(b)
}

fn enable_drdy_irq(on: bool) {
    critical_section::with(|c| {
        if let Some(s) = SHARED.borrow_ref_mut(c).as_mut() {
            s.drdy.clear_interrupt(GpioIrq::EdgeLow);
            s.drdy.set_interrupt_enabled(GpioIrq::EdgeLow, on);
            s.running = on;
        }
    });
    if on {
        // SAFETY: the handler only touches SHARED through a critical section.
        unsafe { cortex_m::peripheral::NVIC::unmask(pac::Interrupt::IO_IRQ_BANK0) };
    } else {
        cortex_m::peripheral::NVIC::mask(pac::Interrupt::IO_IRQ_BANK0);
    }
}

/// The converter stopped: reset and set it up again, then carry on
/// numbering samples by elapsed time.
fn reinit_converter(rst: &mut ResetPin, timer: &Timer0, watchdog: &hal::Watchdog) {
    enable_drdy_irq(false);
    critical_section::with(|c| {
        if let Some(s) = SHARED.borrow_ref_mut(c).as_mut() {
            let stalled_us = timer.get_counter_low().wrapping_sub(s.last_drdy_us);
            let st = adc_init(&mut s.spi, &mut s.cs, rst, &mut s.drdy, timer, watchdog);
            if st.ready {
                let skipped = (stalled_us / PERIOD_US) as u64;
                s.clock.resync(skipped);
                s.last_drdy_us = timer.get_counter_low();
                // A pulse during the stall left the counter waiting; its
                // value is meaningless now.
                while s.pps_rx.read().is_some() {}
            }
        }
    });
    enable_drdy_irq(true);
}

#[interrupt]
fn IO_IRQ_BANK0() {
    critical_section::with(|c| {
        let mut guard = SHARED.borrow_ref_mut(c);
        let Some(s) = guard.as_mut() else { return };
        if !s.drdy.interrupt_status(GpioIrq::EdgeLow) {
            return;
        }
        s.drdy.clear_interrupt(GpioIrq::EdgeLow);
        if !s.running {
            return;
        }
        let t = s.timer.get_counter_low();
        let raw = read_sample(&mut s.spi, &mut s.cs);
        let (index, lost) = s.clock.on_ready(t);
        s.last_drdy_us = t;
        if lost > 0 && !s.events.push(Ev::Lost { first: index - lost as u64, count: lost }) {
            if s.pending_lost == 0 {
                s.pending_lost_first = index - lost as u64;
            }
            s.pending_lost = s.pending_lost.saturating_add(lost);
        }
        // The PIO pushed a value at this same DRDY edge if a pulse came
        // since the previous one.
        if let Some(lead) = s.pps_rx.read() {
            let _ = s.events.push(Ev::Pps { index, lead });
        }
        if s.pending_lost > 0 {
            let first = s.pending_lost_first;
            if s.events.push(Ev::Lost { first, count: s.pending_lost }) {
                s.pending_lost = 0;
            }
        }
        if !s.events.push(Ev::Sample { index, raw }) {
            if s.pending_lost == 0 {
                s.pending_lost_first = index;
            }
            s.pending_lost += 1;
        }
    });
}

/// Stop here and let the watchdog restart the board (if it is running);
/// the next start reports a watchdog reset.
fn halt() -> ! {
    loop {
        cortex_m::asm::nop();
    }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    halt()
}
