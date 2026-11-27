//! skyplan: geometry for a multi-camera meteor camera unit.
//!
//! Where each camera must point for a lens set, how much sky that covers and
//! how sharply, which way to aim the unit to overlap existing stations, the
//! clear opening of each window, and the shape of the front piece.
//!
//! Assumptions used throughout: ideal rectilinear lenses (no distortion), a
//! spherical Earth of radius 6371 km, and a site at ground level.

pub mod chart;
pub mod compare;
pub mod csg;
pub mod earth;
pub mod footprint;
pub mod geom;
pub mod kml;
pub mod layout;
pub mod lid;
pub mod nose;
pub mod optics;
pub mod overlap;
pub mod report;
pub mod sphere;
pub mod stl;
pub mod spectral;
pub mod sun;
pub mod tip;
pub mod windows;

/// Errors are plain sentences for the person running the tool.
pub type Result<T> = std::result::Result<T, String>;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
