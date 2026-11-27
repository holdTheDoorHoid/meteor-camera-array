//! timelight: measure the offset between a camera's recorded frame timestamps
//! and the true time each frame was exposed, using an LED driven by a GPS
//! once-per-second pulse that is visible in a corner of the picture.
//!
//! Modules:
//! - [`model`]: the physics of what the LED patch should look like in a frame.
//! - [`sim`]: a simulator that produces a series from known true parameters.
//! - [`estimate`]: the estimator (fit, uncertainty, failure detection).
//! - [`series`]: reading and writing the CSV series.
//! - [`extract`]: turning decoded pictures into a series.
//! - [`report`]: the plain-language text and the `cam_time_offset` record.
//! - [`timefmt`]: UTC timestamp parsing and formatting.
//! - [`rng`]: a small deterministic random number generator.
//! - [`h264`]: reading H.264 headers (profile, size, CABAC, B-frames).
//! - [`video`]: Matroska reading and writing, decoding, rectangle means.
//! - [`rms`]: GMN RMS's FT files, file names, sessions, frame matching.
//! - [`station`]: the `rms` command (one result per RMS session).
//! - [`rmssim`]: a pretend RMS station for tests.
//! - [`glow`]: the timing light as a large out-of-focus glow; RMS's FF statistics per pixel.
//! - [`glowstudy`]: the `glow-study` command (how big and bright the glow may be).

pub mod estimate;
pub mod extract;
pub mod glow;
pub mod glowstudy;
pub mod h264;
pub mod model;
pub mod report;
pub mod rms;
pub mod rmssim;
pub mod rng;
pub mod series;
pub mod sim;
pub mod station;
pub mod timefmt;
pub mod video;
