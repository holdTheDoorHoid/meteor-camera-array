//! Time service: HUB takes time from G1 (serial messages + pulse) through gpsd
//! and chrony and serves it to the head network; BASE takes time from HUB only.
//! Follows hardware/head-electronics.md section 5.
//!
//! None of these formats allows a comment after a setting on the same line
//! everywhere (Raspberry Pi config.txt and chrony.conf do not), so every
//! setting's comment is on the line directly above it.

use crate::site::Site;

fn block(o: &mut String, why: &[&str], line: &str) {
    for w in why {
        *o += &format!("# {w}\n");
    }
    *o += line;
    *o += "\n\n";
}

pub fn hub_config_txt(_s: &Site) -> String {
    let mut o = String::from("# ADD these lines at the end of /boot/firmware/config.txt on HUB (Raspberry Pi Compute Module 5; same chip as the Pi 5),\n# then reboot. Written by stationkit. NOT verified on hardware.\n\n");
    block(&mut o, &["Turn on the UART on GPIO14/15 (header pins 8 and 10): G1's serial time messages.", "On a Pi 5 this appears as /dev/ttyAMA0 (the debug port is a different one, ttyAMA10)."], "dtparam=uart0=on");
    block(&mut o, &["Kernel pulse-per-second driver on GPIO18, where PPS_HUB arrives: makes /dev/pps0.", "head-electronics.md 5.1. A Pi 5-specific 'pps-rp1' overlay is suggested in one guide;", "try it on the bench only if pps-gpio misbehaves."], "dtoverlay=pps-gpio,gpiopin=18");
    o
}

pub fn hub_gpsd(_s: &Site) -> String {
    let mut o = String::from("# REPLACE /etc/default/gpsd on HUB with this file, then: sudo systemctl restart gpsd\n# Written by stationkit. NOT verified on hardware.\n\n");
    block(&mut o, &["Start gpsd at boot."], "START_DAEMON=\"true\"");
    block(&mut o, &["G1's serial port and the kernel pulse device. gpsd finds the baud rate itself", "(the u-blox MAX-M10S default is 38400)."], "DEVICES=\"/dev/ttyAMA0 /dev/pps0\"");
    block(&mut o, &["-n: read the receiver all the time, even with no client connected, so that", "chrony always gets the serial time through shared memory."], "GPSD_OPTIONS=\"-n\"");
    block(&mut o, &["G1 is not a USB receiver: stop gpsd taking over USB serial devices that are plugged in."], "USBAUTO=\"false\"");
    o
}

pub fn hub_chrony(s: &Site) -> String {
    let mut o = String::from("# REPLACE /etc/chrony/chrony.conf on HUB with this file, then: sudo systemctl restart chrony\n# Written by stationkit from the site file. NOT verified on hardware.\n# It deliberately has no internet servers: GPS is HUB's only time source.\n\n");
    block(&mut o, &[
        "Serial time from G1, which gpsd puts in shared memory segment 0. It only numbers the",
        "seconds, so it is never used on its own (noselect). 'offset 0.2' is a typical lateness of",
        "the serial message (to be checked: 'chronyc sourcestats' should then show NMEA within",
        "about 0.1 s of PPS); 'delay 0.2' tells chrony it is rough.",
    ], "refclock SHM 0 refid NMEA offset 0.2 delay 0.2 noselect");
    block(&mut o, &[
        "The pulse, through the kernel driver: places each second to about a microsecond.",
        "'lock NMEA' takes the number of the second from the serial time. 'prefer' makes it the",
        "source. After the bench measurement of HUB's own pulse delay (head-electronics.md 5.1,",
        "about 58 us reported by one Pi 5 user), add 'offset <seconds>' to this line.",
    ], "refclock PPS /dev/pps0 refid PPS lock NMEA prefer");
    block(&mut o, &["Step the clock, rather than slew it slowly, if it is more than 1 s wrong, but only in", "the first 3 updates after start (HUB may boot with a wrong clock)."], "makestep 1 3");
    block(&mut o, &["Copy the disciplined time to the HUB's real-time clock (needs the clock battery fitted on the carrier board)."], "rtcsync");
    block(&mut o, &["Where chrony remembers how fast this clock runs, between restarts."], "driftfile /var/lib/chrony/chrony.drift");
    block(&mut o, &["Apply the leap-second table (UTC is what everything here uses)."], "leapsectz right/UTC");
    block(&mut o, &[&format!("Serve time to the head network only: BASE ({}) and the cameras.", s.network.base_address)], &format!("allow {}", s.network.subnet));
    block(&mut o, &[
        "If GPS is lost, keep serving the last good time at stratum 10 rather than nothing, so BASE",
        "and the cameras stay together (head-electronics.md 5.1). The time then drifts slowly; the",
        "logs below show when it happened.",
    ], "local stratum 10 orphan");
    block(&mut o, &["Keep records of the clock's behaviour for later checks."], "log tracking measurements statistics refclocks");
    block(&mut o, &["Where those records go."], "logdir /var/log/chrony");
    block(&mut o, &["Optional: hardware time-stamping on the HUB's Ethernet (the Pi 5 supports it; not checked for the Compute Module 5).", "Remove the '#' at the start of the next line to try it on the bench."], "#hwtimestamp eth0");
    o
}

pub fn base_chrony(s: &Site) -> String {
    let mut o = String::from("# REPLACE /etc/chrony/chrony.conf on BASE with this file, then: sudo systemctl restart chrony\n# Written by stationkit from the site file. NOT verified on hardware.\n# HUB is the ONLY time source: no internet servers (they could pull BASE away from GPS time).\n# On Debian and Ubuntu, installing chrony removes systemd-timesyncd; check it is not running.\n\n");
    block(&mut o, &[
        "HUB, the only server. 'iburst' syncs quickly at start; 'minpoll 4 maxpoll 4' asks every",
        "16 s, so BASE follows HUB closely; 'prefer' in case another source is ever added.",
    ], &format!("server {} iburst minpoll 4 maxpoll 4 prefer", s.network.hub_address));
    block(&mut o, &["Step the clock if it is more than 1 s wrong, in the first 3 updates only (at boot).", "Later corrections are gentle, so RMS never sees time jump during a night."], "makestep 1 3");
    block(&mut o, &["Copy the disciplined time to the real-time clock."], "rtcsync");
    block(&mut o, &["Where chrony remembers how fast this clock runs, between restarts."], "driftfile /var/lib/chrony/chrony.drift");
    block(&mut o, &["Apply the leap-second table."], "leapsectz right/UTC");
    block(&mut o, &["Keep records of the clock's behaviour; RMS also writes chrony's error into its nightly summary."], "log tracking measurements statistics");
    block(&mut o, &["Where those records go."], "logdir /var/log/chrony");
    block(&mut o, &["Optional: hardware time-stamping, if BASE's network chip supports it.", "Remove the '#' to try; chrony says in its log if the chip cannot."], "#hwtimestamp *");
    o
}

pub fn test_procedure(s: &Site) -> String {
    let hub = &s.network.hub_address;
    let base = &s.network.base_address;
    format!(r#"# Time service: set-up and test

**Not verified on real hardware.** Written from head-electronics.md section 5 and the usual
gpsd/chrony set-up; nobody has yet run it on this HUB, this GPS board or this BASE.

## Files

| File | Goes to | On |
|---|---|---|
| `hub/config.txt.add` | end of `/boot/firmware/config.txt` | HUB ({hub}) |
| `hub/gpsd` | `/etc/default/gpsd` (replace) | HUB |
| `hub/chrony.conf` | `/etc/chrony/chrony.conf` (replace) | HUB |
| `base/chrony.conf` | `/etc/chrony/chrony.conf` (replace) | BASE ({base}) |

HUB needs the system packages `gpsd`, `gpsd-clients`, `chrony` and `pps-tools`; BASE needs
`chrony`. Installing them is the operator's job, with the owner's agreement (no system
packages are installed by our tools). Keep a copy of each original file before replacing it.

Each camera: in its own web page, set its time server (NTP) to HUB, {hub}.

## Test on HUB, in this order

1. `ls -l /dev/ttyAMA0 /dev/pps0`
   Good: both exist. If `/dev/pps0` is missing, the `dtoverlay` line did not take effect (reboot?).
2. `sudo ppstest /dev/pps0`  (Ctrl-C to stop)
   Good: one line a second, `source 0 - assert <seconds>.<fraction>, sequence: N`, the
   sequence going up by one each second. Nothing printed = no pulse reaching GPIO18 (or no
   GPS fix yet, if G1 is set to pulse only when locked).
3. `gpspipe -w -n 20 | grep TPV`
   Good: lines with `"mode":3` (3-D fix) and a `"time":"...Z"` that matches UTC. Give the
   receiver some minutes under open sky after first power-up.
4. `chronyc sources -v`
   Good: a line starting `#* PPS` (the `*` means chosen) with an offset of a few microseconds
   or less, and a line for `NMEA` (not chosen on purpose, shown as `#?`, `#x` or `#-`).
5. `chronyc tracking`
   Good: `Reference ID : 50505300 (PPS)`, `Stratum : 1`, `System time` offset of a few
   microseconds, `Leap status : Normal`.
6. `chronyc sourcestats`
   Good: PPS `Std Dev` in nanoseconds to a few microseconds; NMEA's `Offset` within about
   0.1 s (otherwise change `offset 0.2` on the NMEA line).
7. After BASE is set up: `sudo chronyc clients`
   Good: BASE's address {base} is listed and its count goes up.

## Test on BASE

1. `systemctl is-active systemd-timesyncd`
   Good: `inactive` (only one time program may run).
2. `chronyc sources -v`
   Good: exactly one line, `^* {hub}`, stratum 1, offset in tens of microseconds.
3. `chronyc tracking`
   Good: `Reference ID` shows {hub}, `Stratum : 2`, `System time` offset under 0.0001 s
   (100 microseconds), `Leap status : Normal`.
4. `timedatectl`
   Good: `System clock synchronized: yes`, `Time zone: UTC` (GMN's multi-camera script sets UTC).
5. Whole seconds: the timing lights cannot see a clock that is wrong by whole seconds
   (interfaces.md section 4). Compare `date -u` once by eye with another UTC clock (a phone
   showing GPS time, or time.gov). Good: same second.
6. Loss of HUB (optional, daytime): unplug HUB's network for a minute. `chronyc sources`
   shows `^?` for HUB; BASE keeps running on its own clock. Plug back in: within a few
   minutes it is `^*` again.
"#)
}
