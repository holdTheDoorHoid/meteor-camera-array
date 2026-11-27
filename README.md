# Meteor camera array

An open-science camera station for recording meteors and meteorite-dropping
fireballs from a backyard, for the [Global Meteor Network](https://globalmeteornetwork.org/).
Two units are planned: a four-camera directional unit (being designed first)
and a seven-camera full-sky dome.

**Status: design on paper and in simulation. Nothing has been built, bought
or tested on real hardware.** Every figure in these documents is labelled as
measured, read from a maker's page, calculated, or estimated.

## Where to start

| File or folder | What it holds |
|---|---|
| [`DECISIONS.md`](DECISIONS.md) | The decision log and source of truth: what has been decided, what each build round found, what is still open. |
| [`docs/four-camera-unit-spec.md`](docs/four-camera-unit-spec.md) | What the first unit must do. |
| [`docs/interfaces.md`](docs/interfaces.md) | The agreement between hardware and software: names, signals, data formats. |
| [`reports/`](reports/) and [`research_notes/`](research_notes/) | The research behind the design: existing meteor networks, cameras, lenses, sensors, prices. |
| [`hardware/`](hardware/) | Electronics design, enclosure and wiring, mount, and the I/O board (KiCad). |
| [`software/`](software/) | Our own tools, each a standalone Rust package with its own README. |

## Software

| Tool | Purpose |
|---|---|
| `software/camcheck` | Bench tester for network camera boards. |
| `software/timelight` | GPS timing-light simulator and analyser. |
| `software/skyplan` | Camera layout, sky coverage and the 3D model of the front piece. |
| `software/stationkit` | Writes station settings from one site file. |
| `software/lightmeter` | Light meter firmware (RP2350), logger and simulator. |
| `software/headctl` | Control program for the helper computer in the outdoor head. |

Each builds with `cargo build` and tests with `cargo test`; none needs
hardware or a network to test. The hardware tools in `hardware/tools/` are
Python and need KiCad 10.

## Licence

Software under GPL-3.0-or-later, hardware designs under CERN-OHL-S-2.0,
documents and data under CC BY 4.0. Which applies to which folder, and the
material from others, is set out in [`LICENSE.md`](LICENSE.md).
