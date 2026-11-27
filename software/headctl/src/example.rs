//! The commented example settings file printed by `headctl example`.

pub const EXAMPLE: &str = r#"# headctl settings — the control program on HUB, the helper computer in the
# outdoor head. Every value below is the default (docs/interfaces.md
# section 9.3, and the pin plan in hardware/enclosure-and-wiring.md
# section 7), so you only need to keep the lines you change. Lines starting
# with # are notes and are ignored. Check a file with:
#     headctl check --config this-file.toml
# Words used below:
#   GPIO line   - one of the helper computer's numbered input/output pins
#                 ("GPIO 17"), not the position on the 40-pin header.
#   sensor bus  - the two-wire (I2C) connection the small sensor chips share.
#   address     - the number each chip on a sensor bus answers to (0x.. is
#                 a number written in hexadecimal, the way datasheets do).
#   dew point   - the temperature at which the outside air would start to
#                 leave dew on a surface.

[station]
# Where the head is, in degrees. Only needed for the cameras-off-in-daylight
# rule (below) and the Sun height shown by "headctl status". North and east
# are positive, so a place in the USA has a negative longitude.
latitude = 39.95
longitude = -75.16

[files]
# Folder for the records (one file per UTC day, headctl-YYYY-MM-DD.jsonl).
records_dir = "/var/lib/headctl/records"
# The "socket": a special file that "headctl status", "headctl cam ..." and
# the other request commands use to talk to the running program.
socket = "/run/headctl/headctl.sock"
# A small file used to make sure only one headctl touches the hardware.
lock = "/run/headctl/headctl.lock"

[timing]
# Change the watchdog signal (WDOG_KICK) this often, in seconds. The
# watchdog needs a change at least once a second.
kick_every_s = 0.5
# A control pass that finishes later than this after it was due does NOT
# kick the watchdog. A stuck program therefore stops the kicks, and the I/O
# board cuts the heaters about 10 s later.
pass_deadline_s = 1.0
# Read every sensor and write the records this often, in seconds.
sensors_every_s = 10.0
# Force the records onto the storage card this often, in seconds. A power cut
# loses at most this much.
sync_every_s = 10.0

[heater]
# Window heaters ON when the outside air is this close to its dew point (°C).
on_within_c = 3.0
# ...and OFF when it is more than this above it (°C). The gap stops the
# heaters flicking on and off.
off_above_c = 5.0
# Never on when the inside of the box is above this (°C).
inside_max_c = 40.0
# At least this long between ordinary changes (seconds). Switching OFF for a
# safety reason (sensor lost, too hot inside, power limit) is immediate.
min_gap_s = 60.0
# What the heaters draw, in watts (used for the power limit).
heater_w = 7.0
# Held off this long while the cameras start (seconds).
startup_hold_s = 30.0

[power]
# Never switch the heaters on if measured power plus heater_w would pass this,
# and switch them off if measured power passes it (watts, measured on the
# 12 V side by the power monitor on the I/O board).
limit_w = 45.0
# The current-sense resistor ("shunt") fitted on the I/O board, in ohms.
# SET THIS to the part actually fitted.
shunt_ohm = 0.01
# Check that the power monitor chip identifies itself as a TI INA226. Set to
# false if a compatible chip from another maker is fitted.
check_id = true
# If the power monitor stops answering, power is estimated as:
# estimate_base_w + estimate_camera_w for each camera that is on
# + estimate_fan_w if the fan is on + heater_w if the heaters are on.
# These are the "clear night" figures from head-electronics.md section 3.1.
estimate_base_w = 12.5
estimate_camera_w = 3.5
estimate_fan_w = 1.0

[cameras]
# At start-up, cameras are switched on one at a time this far apart (s).
stagger_s = 2.0
# "headctl cam-cycle C3" switches C3 off for this long, then on (s).
cycle_off_s = 10.0
# Cameras off in daylight. OFF by default: the owner has not decided this.
# When true, cameras go off when the Sun is more than off_above_deg above
# the horizon and come back when it drops below on_below_deg.
daylight_off = false
off_above_deg = 5.0
on_below_deg = 2.0

[fan]
# Inside fan on above this (°C) and off below this (°C).
on_above_c = 35.0
off_below_c = 30.0

[gpio]
# The GPIO chip device. On a Raspberry Pi 5 / Compute Module 5 with a recent
# system the header pins are on /dev/gpiochip0 (older systems: gpiochip4).
# NOT YET CHECKED on the real board.
chip = "/dev/gpiochip0"
wdog_kick = 22   # header pin 15, output: "I am alive" signal
wdog_ok = 21     # header pin 40, input: high while the watchdog is fed
heat_en = 17     # header pin 11, output: high = window heaters on
fan_en = 27      # header pin 13, output: high = fan on
tl_en = 25       # header pin 22, output: low = timing lights off
rain_oc = 6      # header pin 31, input: low = raining

[gpio.cameras]
# Camera power switches: low = that camera off. Remove a line for a camera
# that is not fitted; it will then never be switched.
C1 = 12   # header pin 32
C2 = 13   # header pin 33
C3 = 16   # header pin 36
C4 = 19   # header pin 35
C5 = 20   # header pin 38

[i2c]
# First sensor bus: header pins 3 and 5 (GPIO 2 and 3). Must run at
# 100 kHz or slower (the cloud sensor's limit), which is the usual default.
bus1 = "/dev/i2c-1"
# Second sensor bus (outside air sensor): a software-driven bus on GPIO 23
# and 24, set up in the boot settings with
#   dtoverlay=i2c-gpio,bus=3,i2c_gpio_sda=23,i2c_gpio_scl=24
# which makes it /dev/i2c-3. NOT YET CHECKED on the real board.
bus2 = "/dev/i2c-3"
cloud_addr = 0x5A    # MLX90614 cloud sensor, first bus
inside_addr = 0x44   # SHT45 inside air sensor, first bus
power_addr = 0x40    # INA226 power monitor, first bus
outside_addr = 0x44  # SHT45 outside air sensor, second bus

[rain]
# Use the rain sensor's serial link for the rain level 0-7. The yes/no rain
# flag (rain_oc above) works either way.
use_serial = true
# The second serial port, on GPIO 4 and 5 (header pins 7 and 29). On a Pi 5
# this is UART2 ("dtoverlay=uart2-pi5" in the boot settings), /dev/ttyAMA2.
# NOT YET CHECKED that this port can be put on these pins on the CM5.
port = "/dev/ttyAMA2"
baud = 9600          # the rain sensor's factory setting
# How long to wait for its answer, in milliseconds.
reply_wait_ms = 300
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{parse, validate, Settings};

    #[test]
    fn example_is_the_defaults() {
        let s = parse(EXAMPLE, "example").unwrap();
        let mut d = Settings::default();
        d.station.latitude = Some(39.95);
        d.station.longitude = Some(-75.16);
        assert_eq!(s, d, "the example file and the built-in defaults must agree");
        let f = validate(&s);
        assert!(f.errors.is_empty(), "{:?}", f.errors);
    }
}
