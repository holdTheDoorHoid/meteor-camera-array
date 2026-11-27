//! camcheck: bench-test network (RTSP) camera boards.
//!
//! The binary (`src/main.rs`) is a thin command-line layer; the work is in these modules
//! so it can be tested without a camera.

pub mod analysis;
pub mod capture;
pub mod config;
pub mod procstat;
pub mod redact;
pub mod report;
pub mod run;
pub mod stats;
pub mod timefmt;
