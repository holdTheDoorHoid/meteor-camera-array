//! The front piece ("nose") that holds the cameras, written as OpenSCAD and
//! checked here by calculation.
//!
//! Design (see the README for the reasoning and the sources of every size):
//!
//! - A flat **plate** (perpendicular to the unit's centre line) that closes the
//!   front of the enclosure. Its front face is Y = 0, its back face Y = -plate_t.
//! - Per camera, a round **pod** along that camera's own centre line, standing
//!   out of the plate. Inside it, from the back:
//!   - a square **board pocket** (open to the back) with four **pads** at the
//!     board's corner holes. The bare camera board is screwed face-down onto
//!     the pads (M2 screws from behind into tapped holes), with **shim washers**
//!     between pad and board to set the sensor at the C-mount flange distance;
//!   - a **datum wall** with the lens thread (1"-32 UN-2B, C-mount) through it.
//!     Its front face is the **datum face**: the lens flange screws down onto it,
//!     so the sensor-to-flange distance is set by this face, the pads and the
//!     shims, not by the lens;
//!   - a **lens cavity** that clears the lens body, with a wider **relief**
//!     where the lens's focus and iris lock screws sweep round as the lens is
//!     screwed in;
//!   - a **window seat** square to the camera: either a ledge with an O-ring
//!     groove for 50 mm round glass held by a threaded retaining ring, or a
//!     female M46 x 0.75 thread for a screw-in 46 mm camera filter sealed by a
//!     flat gasket under its rim;
//!   - a **visor** (rain-and-sun lip) over the upper part of the window, flared
//!     to follow the camera's field so it never enters the view.
//! - Optional **extra ports**: a fifth camera of the same kind (spectral), a
//!   window for the fast camera, a light-meter window, a cloud-sensor opening.
//!   They are placed automatically where they clear everything else.
//!
//! Focus is set by the board shims, not through the window: the lens is set to
//! infinity and full aperture on the bench and locked, then screwed in until
//! its flange seats on the datum face.
//!
//! Coordinates: X right, Y forward (out of the windows), Z up, looking out from
//! behind the unit. Millimetres and degrees. Each camera has its own frame:
//! x its right, y its up, z along its centre line, origin at the centre of its
//! datum face.

use crate::csg::{self, Aabb, Frame, Node};
use crate::geom::{V3, DEG};
use crate::layout::{self, Arrangement, Layout};
use crate::lid;
use crate::optics::{fmt_num, Optics};
use crate::Result;

/// C-mount: 1 inch, 32 threads per inch, flange to image 17.526 mm.
pub const C_MOUNT_FLANGE_MM: f64 = 17.526;
pub const C_MOUNT_MAJOR_MM: f64 = 25.4;
pub const C_MOUNT_PITCH_MM: f64 = 25.4 / 32.0;

/// Basic minor diameter of a 60-degree internal thread (ISO 68-1 / ASME B1.1
/// basic profile): D - 1.082532 P.
pub fn internal_minor(major: f64, pitch: f64) -> f64 {
    major - 1.082532 * pitch
}

// ---------------------------------------------------------------------------
// Parts

/// The outside of a lens, as far as the nose cares.
#[derive(Clone, Debug, PartialEq)]
pub struct LensBody {
    pub name: String,
    pub focal_mm: f64,
    /// Largest body diameter (not counting the lock screws).
    pub body_d: f64,
    /// Flange to the front of the lens, focused at infinity.
    pub length: f64,
    /// How far the lens sticks out behind its flange.
    pub rear: f64,
    /// The widest the light bundle can be where it leaves the lens front.
    /// Bounded by the inside of the lens's own filter thread.
    pub front_clear_d: f64,
    /// Distance from the axis to the tips of the focus and iris lock screws.
    pub screw_r: f64,
    /// Where the lock screws are, as distances in front of the flange.
    pub screw_zone: (f64, f64),
    pub mass_g: f64,
    pub thread_name: String,
    pub thread_major: f64,
    pub thread_pitch: f64,
    pub flange: f64,
    /// f-number at full aperture, when known (sets the entrance pupil's size).
    pub f_number: Option<f64>,
    /// Entrance pupil depth behind the lens front used when the real one is
    /// not given. An ASSUMPTION, never a measurement.
    pub assumed_pupil: f64,
    /// True for a lens focused by turning it in its thread and locking it
    /// (an M12 lens): it has no flange, so the shims do not set its focus.
    pub focus_by_thread: bool,
}

impl LensBody {
    /// Commonlands CIL521-F1.5-CMANIR, from the maker's drawing (rev 1,
    /// 2024-09-09): diameter 39.0, length 40.0 +/- 0.5 (reference), filter
    /// M37 x 0.5, 1"-32 UNF C-mount, 17.5 flange, rear 6.8 (close) to 7.7
    /// (infinity) behind the flange, 110 g. Lock screw positions are not
    /// dimensioned on the drawing: placeholders.
    pub fn cil521() -> LensBody {
        LensBody {
            name: "Commonlands CIL521 (8.5 mm f/1.5)".into(),
            focal_mm: 8.5,
            body_d: 39.0,
            length: 40.5, // 40.0 +/- 0.5 on the drawing; the upper limit is used
            rear: 7.7,
            front_clear_d: internal_minor(37.0, 0.5),
            screw_r: 24.5,
            screw_zone: (4.0, 24.0),
            mass_g: 110.0,
            thread_name: "1\"-32 UN-2B (C-mount)".into(),
            thread_major: C_MOUNT_MAJOR_MM,
            thread_pitch: C_MOUNT_PITCH_MM,
            flange: C_MOUNT_FLANGE_MM,
            f_number: Some(1.5),
            assumed_pupil: ASSUMED_PUPIL_DEPTH_MM,
            focus_by_thread: false,
        }
    }
    /// Tamron M118FM08, from the maker's data sheet: maximum diameter 29,
    /// optical overall length 27.3 (27 at infinity), filter M25.5 x 0.5,
    /// 44 g; drawing shows 20.3 from the axis to the lock screw and 6.1 at the
    /// mount end. Lock screw axial positions: placeholders.
    pub fn m118fm08() -> LensBody {
        LensBody {
            name: "Tamron M118FM08 (8 mm f/1.4)".into(),
            focal_mm: 8.0,
            body_d: 29.0,
            length: 27.3,
            rear: 6.1,
            front_clear_d: internal_minor(25.5, 0.5),
            screw_r: 20.3,
            screw_zone: (3.0, 20.0),
            mass_g: 44.0,
            thread_name: "1\"-32 UN-2B (C-mount)".into(),
            thread_major: C_MOUNT_MAJOR_MM,
            thread_pitch: C_MOUNT_PITCH_MM,
            flange: C_MOUNT_FLANGE_MM,
            f_number: Some(1.4),
            assumed_pupil: ASSUMED_PUPIL_DEPTH_MM,
            focus_by_thread: false,
        }
    }
    /// Commonlands CIL059-F1.7-M12BNIR: a small screw-in (M12 x 0.5) 6 mm
    /// class lens, 5.9 mm focal length, f/1.7, 9.0 mm image circle, 10.5 g
    /// (Commonlands pages, read 2026-11-26; use the NIR variant, without the
    /// infrared-cut filter, so the spectrum reaches 800 nm). It screws
    /// straight into an M12 x 0.5 thread cut in the datum wall, the same
    /// thread as the camera board's own lens holder, and is focused by turning
    /// it and locking it with a thin M12 nut. Every size below except the
    /// thread, focal length, f-number and mass is a PLACEHOLDER: no drawing
    /// was read.
    pub fn cil059() -> LensBody {
        LensBody {
            name: "Commonlands CIL059 (5.9 mm f/1.7, M12 screw-in; body sizes PLACEHOLDERS)".into(),
            focal_mm: 5.9,
            // Lock nut on the lens in front of the datum face (PLACEHOLDER).
            body_d: 16.0,
            // Lens front in front of the datum face, from an assumed total
            // length of about 23.5 mm from front to sensor (PLACEHOLDER).
            length: 6.0,
            rear: 12.0,
            front_clear_d: 9.0,
            screw_r: 0.0,
            screw_zone: (0.0, 0.0),
            mass_g: 10.5 + 2.0,
            thread_name: "M12 x 0.5 (the camera board's own lens-holder thread)".into(),
            thread_major: 12.0,
            thread_pitch: 0.5,
            flange: C_MOUNT_FLANGE_MM,
            f_number: Some(1.7),
            // Small lenses of this kind have their stop close behind the
            // front element. ASSUMPTION.
            assumed_pupil: 3.0,
            focus_by_thread: true,
        }
    }
    /// `cil521`, `m118fm08`, `cil059`, or `custom:DIAMETER,LENGTH,REAR,FRONT_CLEAR,SCREW_R`.
    pub fn parse(s: &str) -> Result<LensBody> {
        let t = s.trim().to_ascii_lowercase();
        match t.as_str() {
            "cil521" | "commonlands" | "commonlands-cil521" => return Ok(LensBody::cil521()),
            "m118fm08" | "tamron" | "tamron-m118fm08" => return Ok(LensBody::m118fm08()),
            "cil059" | "commonlands-cil059" => return Ok(LensBody::cil059()),
            _ => {}
        }
        let bad = || format!("could not read the lens body \"{s}\". Use cil521, m118fm08, cil059, or custom:DIAMETER,LENGTH,REAR,FRONT_CLEAR,SCREW_R in mm (a C-mount lens is assumed)");
        let rest = t.strip_prefix("custom:").ok_or_else(bad)?;
        let v: Vec<f64> = rest.split(',').map(|x| x.trim().parse::<f64>()).collect::<std::result::Result<_, _>>().map_err(|_| bad())?;
        if v.len() != 5 || v.iter().any(|x| !x.is_finite()) {
            return Err(bad());
        }
        let lb = LensBody {
            name: format!("custom C-mount lens ({} mm across, {} mm long)", fmt_num(v[0]), fmt_num(v[1])),
            focal_mm: 0.0,
            body_d: v[0],
            length: v[1],
            rear: v[2],
            front_clear_d: v[3],
            screw_r: v[4],
            screw_zone: (0.0, v[1] * 0.7),
            mass_g: 0.0,
            f_number: None,
            ..LensBody::cil521()
        };
        Ok(lb)
    }
    fn validate(&self) -> Result<()> {
        let ok = |v: f64, lo: f64, hi: f64| v.is_finite() && v >= lo && v <= hi;
        if !ok(self.body_d, self.thread_major + 1.5, 120.0) {
            return Err(format!(
                "lens diameter must be between {} and 120 mm (a lens is wider than the thread it screws in with; a C-mount lens is at least 27 mm)",
                fmt_num(self.thread_major + 1.5)
            ));
        }
        if !ok(self.length, 5.0, 200.0) {
            return Err("lens length must be between 5 and 200 mm".into());
        }
        if !ok(self.rear, 0.0, self.flange - 3.0) {
            return Err(format!("the lens may stick out at most {} mm behind its flange, or it would hit the sensor", fmt_num(self.flange - 3.0)));
        }
        if !ok(self.front_clear_d, 2.0, self.body_d) {
            return Err("the lens front clear diameter must be between 2 mm and the lens diameter".into());
        }
        if !ok(self.screw_r, 0.0, 100.0) {
            return Err("lock screw radius must be between 0 and 100 mm".into());
        }
        if let Some(n) = self.f_number {
            if !ok(n, 0.5, 32.0) {
                return Err("lens f-number must be between 0.5 and 32".into());
            }
        }
        if !ok(self.assumed_pupil, 0.0, self.length + self.flange) {
            return Err("assumed pupil depth must be between 0 and the lens length plus its flange distance".into());
        }
        Ok(())
    }
}

/// A bare camera board (lens holder removed).
#[derive(Clone, Debug, PartialEq)]
pub struct BoardSpec {
    /// Square side.
    pub size: f64,
    /// Corner mounting holes, centres on a square of this side.
    pub hole_square: f64,
    /// From the front of the circuit board to the light-sensitive surface.
    pub sensor_above_pcb: f64,
    pub pcb_t: f64,
    /// Parts and connectors behind the circuit board.
    pub back_depth: f64,
    /// Tallest part on the sensor side other than the sensor.
    pub front_part_h: f64,
    /// Room left behind each board for its cable and connector.
    pub cable_room: f64,
    pub mass_g: f64,
}

impl Default for BoardSpec {
    fn default() -> Self {
        BoardSpec { size: 38.0, hole_square: 33.6, sensor_above_pcb: 1.8, pcb_t: 1.6, back_depth: 8.0, front_part_h: 2.5, cable_room: 30.0, mass_g: 9.5 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WindowKind {
    /// Round flat glass on an O-ring, held by a threaded retaining ring.
    Glass,
    /// A screw-in camera filter, sealed by a flat gasket under its rim.
    Filter,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WindowSpec {
    pub kind: WindowKind,
    pub glass_od: f64,
    pub glass_thick: f64,
    pub ring_major: f64,
    pub ring_pitch: f64,
    pub ring_t: f64,
    pub filter_major: f64,
    pub filter_pitch: f64,
    pub filter_thread_len: f64,
    pub filter_rim_od: f64,
    pub filter_rim_h: f64,
    pub filter_clear: f64,
}

impl WindowSpec {
    pub fn glass50() -> WindowSpec {
        WindowSpec {
            kind: WindowKind::Glass,
            glass_od: 50.0,
            glass_thick: 3.0,
            ring_major: 52.0,
            ring_pitch: 0.75,
            ring_t: 3.0,
            filter_major: 46.0,
            filter_pitch: 0.75,
            filter_thread_len: 4.0,
            filter_rim_od: 49.0,
            filter_rim_h: 4.5,
            filter_clear: 43.0,
        }
    }
    pub fn filter46() -> WindowSpec {
        WindowSpec { kind: WindowKind::Filter, ..WindowSpec::glass50() }
    }
    pub fn parse(s: &str) -> Result<WindowSpec> {
        match s.trim().to_ascii_lowercase().as_str() {
            "glass50" | "glass" | "50" => Ok(WindowSpec::glass50()),
            "filter46" | "filter" | "46" => Ok(WindowSpec::filter46()),
            _ => Err(format!("unknown window \"{s}\": use glass50 (50 mm round glass) or filter46 (46 mm screw-in filter)")),
        }
    }
    pub fn describe(&self) -> String {
        match self.kind {
            WindowKind::Glass => format!(
                "{} mm round glass, {} mm thick, on an O-ring, held by an M{} x {} retaining ring",
                fmt_num(self.glass_od),
                fmt_num(self.glass_thick),
                fmt_num(self.ring_major),
                fmt_num(self.ring_pitch)
            ),
            WindowKind::Filter => format!(
                "{} mm screw-in filter (M{} x {}), flat gasket under its rim",
                fmt_num(self.filter_major),
                fmt_num(self.filter_major),
                fmt_num(self.filter_pitch)
            ),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExtraKind {
    /// Same board, lens and window as the main cameras (spectral camera).
    Camera,
    /// A flat window of this clear diameter (fast camera, light meter).
    Window(f64),
    /// An opening to the air of this diameter (cloud sensor).
    Opening(f64),
}

/// Which way from the centre of the plate to look for room for an extra port.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    Below,
    Above,
    Left,
    Right,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExtraPort {
    pub name: String,
    pub kind: ExtraKind,
    pub turn_deg: f64,
    pub tilt_deg: f64,
    /// Look for room only in this direction (None: nearest place in any direction).
    pub side: Option<Side>,
}

pub const DEFAULT_EXTRAS: &str = "C5=camera; F1=window:32; L1=window:12; S1=opening:14";
/// Revision 3 keeps the spectral camera below the main cameras, as the
/// enclosure layout assumes; its grating makes it longer, and the nearest
/// free place would otherwise be above them.
pub const DEFAULT_EXTRAS_REV3: &str = "C5=camera below; F1=window:32; L1=window:12; S1=opening:14";

/// `NAME=camera`, `NAME=window:CLEAR`, `NAME=opening:DIAMETER`, each optionally
/// followed by `@TURN,TILT` and by a placement hint `below`, `above`, `left`
/// or `right`; items separated by `;`. `none` for no extras.
pub fn parse_extras(s: &str) -> Result<Vec<ExtraPort>> {
    let t = s.trim();
    if t.is_empty() || t.eq_ignore_ascii_case("none") {
        return Ok(Vec::new());
    }
    let mut v = Vec::new();
    for item in t.split(';').map(str::trim).filter(|x| !x.is_empty()) {
        let bad = || format!("could not read the extra port \"{item}\". Write NAME=camera, NAME=window:CLEAR_MM or NAME=opening:DIAMETER_MM, optionally @TURN,TILT and below/above/left/right; separate ports with ';'");
        let (item, side) = {
            let low = item.to_ascii_lowercase();
            let mut found = None;
            for (w, sd) in [("below", Side::Below), ("above", Side::Above), ("left", Side::Left), ("right", Side::Right)] {
                if low.ends_with(w) && low.len() > w.len() && low.as_bytes()[low.len() - w.len() - 1] == b' ' {
                    found = Some((item[..item.len() - w.len()].trim(), Some(sd)));
                }
            }
            found.unwrap_or((item, None))
        };
        let (name, rest) = item.split_once('=').ok_or_else(bad)?;
        let name = name.trim();
        if name.is_empty() || name.len() > 12 || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            return Err(format!("extra port name \"{name}\" must be 1 to 12 letters, digits, - or _"));
        }
        let (kind_s, aim) = match rest.split_once('@') {
            Some((k, a)) => (k.trim(), Some(a)),
            None => (rest.trim(), None),
        };
        let (kname, size) = match kind_s.split_once(':') {
            Some((k, d)) => (k.trim().to_ascii_lowercase(), Some(d.trim().parse::<f64>().map_err(|_| bad())?)),
            None => (kind_s.to_ascii_lowercase(), None),
        };
        let kind = match (kname.as_str(), size) {
            ("camera", None) => ExtraKind::Camera,
            ("window", Some(d)) if d.is_finite() && (3.0..=80.0).contains(&d) => ExtraKind::Window(d),
            ("opening", Some(d)) if d.is_finite() && (3.0..=80.0).contains(&d) => ExtraKind::Opening(d),
            ("window", _) | ("opening", _) => return Err(format!("{name}: give a diameter between 3 and 80 mm, such as window:12")),
            _ => return Err(bad()),
        };
        let (turn, tilt) = match aim {
            None => (0.0, 0.0),
            Some(a) => {
                let (x, y) = a.split_once(',').ok_or_else(bad)?;
                let x: f64 = x.trim().parse().map_err(|_| bad())?;
                let y: f64 = y.trim().parse().map_err(|_| bad())?;
                if !(x.is_finite() && y.is_finite() && x.abs() <= 45.0 && y.abs() <= 45.0) {
                    return Err(format!("{name}: turn and tilt must be within 45 degrees"));
                }
                (x, y)
            }
        };
        v.push(ExtraPort { name: name.to_string(), kind, turn_deg: turn, tilt_deg: tilt, side });
    }
    if v.len() > 8 {
        return Err("at most 8 extra ports".into());
    }
    Ok(v)
}

// ---------------------------------------------------------------------------
// Revision 3 additions: timing-light fibres, window heaters, grating, lid

/// A straight channel for a plastic optical fibre, from the back of the plate
/// to the inner lip of the camera's visor (interfaces.md 9.5).
#[derive(Clone, Debug, PartialEq)]
pub struct FibreSpec {
    pub bore_d: f64,
    pub fibre_d: f64,
    /// Where along the top edge of the picture to aim: 0 = top centre, 1 = top corner.
    pub across: f64,
    /// Aim point below the top edge, as a fraction of the picture height.
    pub row: f64,
    /// Counterbore for adhesive at the outer end.
    pub cb_d: f64,
    pub cb_depth: f64,
}

impl Default for FibreSpec {
    fn default() -> Self {
        FibreSpec { bore_d: 2.4, fibre_d: 2.2, across: 0.5, row: 0.03, cb_d: 4.0, cb_depth: 3.0 }
    }
}

/// Revision 4: the timing-light tip piece (candidate A of interfaces.md
/// 10.2). A small separate part bolted to the end of the visor at the fibre
/// channel's outer end. Inside it a clear acrylic (PMMA) light pipe with two
/// 45-degree mirror faces (a periscope) takes the light from the fibre end,
/// carries it inwards along an arm and sends it back towards the lens from a
/// point at the top edge of the picture. The fibre itself is never bent.
#[derive(Clone, Debug, PartialEq)]
pub struct TipSpec {
    /// Light pipe cross-section (square), mm.
    pub pipe_w: f64,
    /// Holder arm thickness along the camera axis, mm (the pipe sits inside it).
    pub arm_t: f64,
    /// Material round the pipe in the holder arm, each side, mm.
    pub arm_wall: f64,
    /// Mounting pad on the outside of the visor at its end: length back
    /// from the lip, and width across, mm.
    pub pad_len: f64,
    pub pad_w: f64,
    /// Two M2 screws hold the tip piece; tap drill and thread depth, mm.
    pub screw_tap_d: f64,
    pub screw_depth: f64,
    /// Largest share of the picture the masked rectangle may take.
    pub max_mask_frac: f64,
}

impl Default for TipSpec {
    fn default() -> Self {
        TipSpec { pipe_w: 2.5, arm_t: 4.0, arm_wall: 0.8, pad_len: 8.0, pad_w: 13.0, screw_tap_d: 1.6, screw_depth: 6.0, max_mask_frac: 0.05 }
    }
}

/// A flexible strip heater laid round the inside of a pod or port, just behind its window.
#[derive(Clone, Debug, PartialEq)]
pub struct HeaterSpec {
    pub width: f64,
    pub thick: f64,
    pub wire_d: f64,
}

impl Default for HeaterSpec {
    fn default() -> Self {
        HeaterSpec { width: 10.0, thick: 0.5, wire_d: 3.0 }
    }
}

impl HeaterSpec {
    /// `WIDTHxTHICK`, such as `10x0.5`.
    pub fn parse(s: &str) -> Result<HeaterSpec> {
        let bad = || format!("could not read the heater strip \"{s}\"; write WIDTHxTHICKNESS in mm, such as 10x0.5");
        let (w, t) = s.trim().to_ascii_lowercase().split_once('x').map(|(a, b)| (a.trim().to_string(), b.trim().to_string())).ok_or_else(bad)?;
        let w: f64 = w.parse().map_err(|_| bad())?;
        let t: f64 = t.parse().map_err(|_| bad())?;
        Ok(HeaterSpec { width: w, thick: t, ..HeaterSpec::default() })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GratingShape {
    /// Square of this side, mm.
    Square(f64),
    /// Round, of this diameter, mm.
    Round(f64),
}

/// A transmission grating between the spectral camera's lens and its window,
/// held in a round carrier so it can be turned to any angle at assembly.
#[derive(Clone, Debug, PartialEq)]
pub struct GratingSpec {
    pub shape: GratingShape,
    pub thick: f64,
    /// Assumed unusable edge all round (the clear opening is this much in from each edge).
    pub border: f64,
    pub lines_per_mm: f64,
    /// Which camera holds it.
    pub camera: String,
}

impl Default for GratingSpec {
    fn default() -> Self {
        GratingSpec { shape: GratingShape::Square(25.0), thick: 3.0, border: 1.5, lines_per_mm: 600.0, camera: "C5".into() }
    }
}

impl GratingSpec {
    /// `25x25x3` (square), `round:25x3`, or `none`.
    pub fn parse(s: &str) -> Result<Option<GratingSpec>> {
        let t = s.trim().to_ascii_lowercase();
        if t == "none" || t.is_empty() {
            return Ok(None);
        }
        let bad = || format!("could not read the grating \"{s}\"; write SIDExSIDExTHICK for a square one (25x25x3), round:DIAMETERxTHICK for a round one (round:25x3), or none");
        let nums = |x: &str| -> Result<Vec<f64>> { x.split('x').map(|v| v.trim().parse::<f64>().map_err(|_| bad())).collect() };
        let g = if let Some(r) = t.strip_prefix("round:") {
            let v = nums(r)?;
            if v.len() != 2 {
                return Err(bad());
            }
            GratingSpec { shape: GratingShape::Round(v[0]), thick: v[1], ..GratingSpec::default() }
        } else {
            let v = nums(&t)?;
            if v.len() != 3 {
                return Err(bad());
            }
            if (v[0] - v[1]).abs() > 1e-9 {
                return Err("only square or round gratings are handled; give the same width and height, such as 25x25x3".into());
            }
            GratingSpec { shape: GratingShape::Square(v[0]), thick: v[2], ..GratingSpec::default() }
        };
        Ok(Some(g))
    }
    pub fn describe(&self) -> String {
        match self.shape {
            GratingShape::Square(a) => format!("{} mm square, {} mm thick", fmt_num(a), fmt_num(self.thick)),
            GratingShape::Round(d) => format!("{} mm round, {} mm thick", fmt_num(d), fmt_num(self.thick)),
        }
    }
    /// Radius of the circle that holds the whole grating (half its diagonal for a square).
    pub fn outer_r(&self) -> f64 {
        match self.shape {
            GratingShape::Square(a) => a / std::f64::consts::SQRT_2,
            GratingShape::Round(d) => d / 2.0,
        }
    }
    /// Radius of the largest circle inside the clear opening. Because the
    /// grating may be turned to any angle, this circle is what the view must
    /// pass through.
    pub fn clear_r(&self) -> f64 {
        match self.shape {
            GratingShape::Square(a) => a / 2.0 - self.border,
            GratingShape::Round(d) => d / 2.0 - self.border,
        }
    }
    fn validate(&self) -> Result<()> {
        let size = match self.shape {
            GratingShape::Square(a) | GratingShape::Round(a) => a,
        };
        if !(size.is_finite() && (5.0..=80.0).contains(&size)) {
            return Err("grating size must be between 5 and 80 mm".into());
        }
        if !(self.thick.is_finite() && (0.3..=10.0).contains(&self.thick)) {
            return Err("grating thickness must be between 0.3 and 10 mm".into());
        }
        if !(self.border.is_finite() && self.border >= 0.0 && self.clear_r() > 1.0) {
            return Err("the grating's unusable border leaves no clear opening".into());
        }
        if !(self.lines_per_mm.is_finite() && (10.0..=3000.0).contains(&self.lines_per_mm)) {
            return Err("grating lines per mm must be between 10 and 3000".into());
        }
        Ok(())
    }
}

/// One plate-to-lid bolt size: ISO 273 medium clearance hole, and the
/// diameter the head with its sealing washer needs on the plate.
#[derive(Clone, Debug, PartialEq)]
pub struct BoltSize {
    pub name: String,
    pub d: f64,
    pub clear_d: f64,
    pub head_d: f64,
    /// Tap drill, for a bolt put in from inside the lid into a blind thread in the plate.
    pub tap_d: f64,
}

impl BoltSize {
    pub fn parse(s: &str) -> Result<BoltSize> {
        // (thread, clearance hole ISO 273 medium, head with bonded sealing washer, tap drill)
        let table = [(3.0, 3.4, 7.5, 2.5), (4.0, 4.5, 9.0, 3.3), (5.0, 5.5, 10.5, 4.2), (6.0, 6.6, 12.5, 5.0), (8.0, 9.0, 16.0, 6.8)];
        let t = s.trim().to_ascii_uppercase();
        let d: f64 = t.strip_prefix('M').and_then(|x| x.parse().ok()).ok_or_else(|| format!("bolt size \"{s}\" not understood; use M3, M4, M5, M6 or M8"))?;
        let row = table.iter().find(|r| (r.0 - d).abs() < 1e-9).ok_or_else(|| format!("bolt size \"{s}\" not in the table; use M3, M4, M5, M6 or M8"))?;
        Ok(BoltSize { name: format!("M{}", fmt_num(d)), d, clear_d: row.1, head_d: row.2, tap_d: row.3 })
    }
}

/// The box lid the plate bolts to, and how the plate sits on it.
#[derive(Clone, Debug, PartialEq)]
pub struct LidSpec {
    pub width: f64,
    pub height: f64,
    /// Plate top edge below the lid's top edge.
    pub top_gap: f64,
    /// Plate centre to the right of the lid's centre (looking out from behind).
    pub shift: f64,
    /// Lid corner screw centres in from each edge. PLACEHOLDER.
    pub corner_inset: f64,
    /// Keep-out radius round each lid corner screw. PLACEHOLDER.
    pub corner_keepout: f64,
    pub bolt: BoltSize,
    /// Least gasket land from the cut-out to the plate edge and to any bolt hole.
    pub land: f64,
    /// Room between the cut-out and anything that passes through it.
    pub cutout_clear: f64,
    /// Tray pillar positions (x, z in the nose's coordinates): bolts go here.
    pub pillars: Vec<(f64, f64)>,
    pub max_spacing: f64,
    pub min_bolts: usize,
}

impl Default for LidSpec {
    fn default() -> Self {
        LidSpec {
            width: 230.0,
            height: 280.0,
            top_gap: 8.0,
            shift: 0.0,
            corner_inset: 10.0,
            corner_keepout: 12.0,
            bolt: BoltSize::parse("M5").unwrap_or(BoltSize { name: "M5".into(), d: 5.0, clear_d: 5.5, head_d: 10.5, tap_d: 4.2 }),
            land: 10.0,
            cutout_clear: 2.0,
            pillars: vec![(-80.0, 86.0), (80.0, 86.0), (-80.0, -113.0), (80.0, -113.0)],
            max_spacing: 80.0,
            min_bolts: 8,
        }
    }
}

/// `X,Z; X,Z; ...` tray pillar positions.
pub fn parse_pillars(s: &str) -> Result<Vec<(f64, f64)>> {
    let mut v = Vec::new();
    for item in s.split(';').map(str::trim).filter(|x| !x.is_empty()) {
        let bad = || format!("could not read the pillar position \"{item}\"; write X,Z in mm, separated by ';'");
        let (x, z) = item.split_once(',').ok_or_else(bad)?;
        let x: f64 = x.trim().parse().map_err(|_| bad())?;
        let z: f64 = z.trim().parse().map_err(|_| bad())?;
        if !(x.is_finite() && z.is_finite() && x.abs() < 500.0 && z.abs() < 500.0) {
            return Err(bad());
        }
        v.push((x, z));
    }
    if v.len() > 12 {
        return Err("at most 12 pillar positions".into());
    }
    Ok(v)
}

impl LidSpec {
    fn validate(&self) -> Result<()> {
        let ok = |v: f64, lo: f64, hi: f64| v.is_finite() && v >= lo && v <= hi;
        if !(ok(self.width, 50.0, 1000.0) && ok(self.height, 50.0, 1000.0)) {
            return Err("lid width and height must be between 50 and 1000 mm".into());
        }
        if !(ok(self.top_gap, -100.0, 500.0) && ok(self.shift, -500.0, 500.0)) {
            return Err("plate position on the lid is out of range".into());
        }
        if !(ok(self.corner_inset, 0.0, 100.0) && ok(self.corner_keepout, 0.0, 100.0)) {
            return Err("lid corner screw inset and keep-out must be between 0 and 100 mm".into());
        }
        if !(ok(self.land, 1.0, 50.0) && ok(self.cutout_clear, 0.0, 30.0)) {
            return Err("gasket land must be 1 to 50 mm and cut-out clearance 0 to 30 mm".into());
        }
        if !(ok(self.max_spacing, 20.0, 500.0) && (3..=40).contains(&self.min_bolts)) {
            return Err("bolt spacing must be 20 to 500 mm and the bolt count 3 to 40".into());
        }
        Ok(())
    }
}

/// Entrance pupil depth assumed for the timing-light predictions when
/// `--pupil-depth` is not given. An ASSUMPTION, not a measured value.
pub const ASSUMED_PUPIL_DEPTH_MM: f64 = 15.0;

// ---------------------------------------------------------------------------
// Parameters

#[derive(Clone, Debug, PartialEq)]
pub struct NoseParams {
    pub lens: LensBody,
    pub board: BoardSpec,
    pub window: WindowSpec,
    /// Lens front to the window's inner face.
    pub gap: f64,
    /// Radial clearance round the lens body, and round the lock screws.
    pub body_clear: f64,
    pub screw_clear: f64,
    /// Radial clearance of the window glass in its seat.
    pub seat_clear: f64,
    /// Clearance of the board in its pocket (each side).
    pub board_clear: f64,
    /// Thickness of the wall the lens screws into (thread length in the nose).
    pub datum_wall: f64,
    /// Material outside the largest bore of each pod.
    pub pod_wall: f64,
    /// Wall of the square light shroud round each board.
    pub tube_wall: f64,
    /// Least material between the bores of different cameras and ports.
    pub wall_min: f64,
    pub pad_d: f64,
    /// Tap drill for M2 (the board screws).
    pub tap_d: f64,
    pub tap_depth: f64,
    /// Shim stack under each board corner when the board is at the nominal
    /// position; removing or adding shims moves the sensor by that much.
    pub shim: f64,
    pub plate_t: f64,
    pub border: f64,
    pub visor_len: f64,
    pub visor_thick: f64,
    /// How far round the window the visor reaches, degrees (180 = upper half).
    pub visor_angle: f64,
    /// Extra angle added to the field for every clearance, degrees.
    pub field_margin_deg: f64,
    /// Extra radius added to every light-path clearance, mm.
    pub clear_margin: f64,
    /// O-ring cross-section under the glass.
    pub oring_cs: f64,
    /// Least gap between two boards (with their cable room).
    pub board_gap: f64,
    /// How far each small port stands out in front of the plate.
    pub port_len: f64,
    pub extras: Vec<ExtraPort>,
    /// Entrance pupil depth behind the lens front, if known. When given, the
    /// light bundle is bounded by the ideal lens's pupil (focal length /
    /// f-number) as well as by the lens front; when not, by the lens front
    /// alone (safe, but larger).
    pub pupil_depth: Option<f64>,
    /// The simplified printable fit-check version.
    pub fit_check: bool,
    /// Revision 3 (all off by default, so revision 2 is unchanged).
    pub fibre: Option<FibreSpec>,
    pub heater: Option<HeaterSpec>,
    pub grating: Option<GratingSpec>,
    pub lid: Option<LidSpec>,
    /// Least material round the fibre channels, heater seats, wire passages and bolt holes.
    pub small_wall: f64,
    /// Revision 4 (off by default). The spectral camera's own lens body, when
    /// it differs from the main cameras' (None: the same lens as C1-C4).
    pub c5_lens: Option<LensBody>,
    /// Entrance pupil depth of the spectral camera's own lens, if known.
    pub c5_pupil_depth: Option<f64>,
    /// The timing-light tip piece at each visor lip.
    pub tip: Option<TipSpec>,
}

impl Default for NoseParams {
    fn default() -> Self {
        NoseParams {
            lens: LensBody::cil521(),
            board: BoardSpec::default(),
            window: WindowSpec::glass50(),
            gap: 2.0,
            body_clear: 1.0,
            screw_clear: 1.0,
            seat_clear: 0.15,
            board_clear: 0.3,
            datum_wall: 5.0,
            pod_wall: 3.0,
            tube_wall: 2.5,
            wall_min: 3.0,
            pad_d: 5.6, // overlaps the pocket wall slightly, so the pad joins it
            tap_d: 1.6,
            tap_depth: 6.0,
            shim: 0.3,
            plate_t: 8.0,
            border: 15.0,
            visor_len: 20.0,
            visor_thick: 2.5,
            visor_angle: 200.0,
            field_margin_deg: 1.5,
            clear_margin: 0.5,
            oring_cs: 1.5,
            board_gap: 2.0,
            port_len: 10.0,
            extras: parse_extras(DEFAULT_EXTRAS).unwrap_or_default(),
            pupil_depth: None,
            fit_check: false,
            fibre: None,
            heater: None,
            grating: None,
            lid: None,
            small_wall: 1.5,
            c5_lens: None,
            c5_pupil_depth: None,
            tip: None,
        }
    }
}

impl NoseParams {
    /// The printable fit-check version: no threads, no O-ring groove,
    /// generous clearances, thicker walls.
    pub fn fit_check_version(&self) -> NoseParams {
        NoseParams {
            body_clear: self.body_clear.max(2.0),
            screw_clear: self.screw_clear.max(2.0),
            seat_clear: self.seat_clear.max(0.5),
            board_clear: self.board_clear.max(1.0),
            pod_wall: self.pod_wall.max(3.0),
            tube_wall: self.tube_wall.max(2.5),
            tap_d: 1.8,
            fit_check: true,
            ..self.clone()
        }
    }

    /// Revision 3 with every addition at its default.
    pub fn revision3(&self) -> NoseParams {
        NoseParams {
            fibre: Some(FibreSpec::default()),
            heater: Some(HeaterSpec::default()),
            grating: Some(GratingSpec::default()),
            lid: Some(LidSpec::default()),
            ..self.clone()
        }
    }

    /// Revision 4: revision 3 plus the timing-light tip piece and the small
    /// M12 lens on the spectral camera (so the 25 mm grating covers its view).
    pub fn revision4(&self) -> NoseParams {
        NoseParams { tip: Some(TipSpec::default()), c5_lens: Some(LensBody::cil059()), ..self.revision3() }
    }

    pub fn validate(&self) -> Result<()> {
        self.lens.validate()?;
        if let Some(l) = &self.c5_lens {
            l.validate()?;
        }
        if let Some(d) = self.c5_pupil_depth {
            let l = self.c5_lens.as_ref().unwrap_or(&self.lens);
            if !(d.is_finite() && d >= 0.0 && d <= l.length + l.flange) {
                return Err("the spectral camera's pupil depth must be between 0 and its lens length plus its flange distance".into());
            }
        }
        if let Some(t) = &self.tip {
            if self.fibre.is_none() {
                return Err("the timing-light tip piece sits at the end of the fibre channel; switch on the fibre channels too (--fibres or --rev4)".into());
            }
            let ok = |v: f64, lo: f64, hi: f64| v.is_finite() && v >= lo && v <= hi;
            if !(ok(t.pipe_w, 1.0, 6.0) && ok(t.arm_t, t.pipe_w + 0.5, 12.0) && ok(t.arm_wall, 0.5, 4.0) && ok(t.pad_len, 4.0, 20.0) && ok(t.pad_w, 8.0, 30.0)) {
                return Err("tip piece sizes are out of range (light pipe 1 to 6 mm, arm thicker than the pipe and at most 12 mm)".into());
            }
            if !(ok(t.screw_tap_d, 1.0, 3.0) && ok(t.screw_depth, 2.0, t.pad_len) && ok(t.max_mask_frac, 0.001, 0.5)) {
                return Err("tip piece screw hole or masked-area limit is out of range".into());
            }
        }
        let ok = |v: f64, lo: f64, hi: f64| v.is_finite() && v >= lo && v <= hi;
        if !ok(self.small_wall, 0.3, 10.0) {
            return Err("the least material round the small bores must be between 0.3 and 10 mm".into());
        }
        if let Some(fb) = &self.fibre {
            if !(ok(fb.fibre_d, 0.25, 6.0) && ok(fb.bore_d, fb.fibre_d + 0.05, 8.0)) {
                return Err("the fibre channel must be wider than the fibre (fibre 0.25 to 6 mm, channel up to 8 mm)".into());
            }
            if !(ok(fb.across, 0.0, 1.0) && ok(fb.row, 0.0, 0.1)) {
                return Err("the fibre aim point: across must be 0 (top centre) to 1 (top corner), and the row 0 to 10% of the picture height".into());
            }
            if !(ok(fb.cb_d, fb.bore_d, 10.0) && ok(fb.cb_depth, 0.0, 15.0)) {
                return Err("the fibre counterbore must be at least as wide as the channel and at most 15 mm deep".into());
            }
            if self.visor_len <= 0.0 {
                return Err("the timing-light fibres end at the visor lip; give a visor length above 0".into());
            }
        }
        if let Some(h) = &self.heater {
            if !(ok(h.width, 2.0, 40.0) && ok(h.thick, 0.05, 3.0) && ok(h.wire_d, 1.0, 8.0)) {
                return Err("heater strip: width 2 to 40 mm, thickness 0.05 to 3 mm, wire passage 1 to 8 mm".into());
            }
        }
        if let Some(g) = &self.grating {
            g.validate()?;
            if self.window.kind == WindowKind::Filter {
                return Err("the grating seat is made for the glass window; use --window glass50 with --grating".into());
            }
        }
        if let Some(l) = &self.lid {
            l.validate()?;
        }
        let checks: [(f64, f64, f64, &str); 23] = [
            (self.board.size, 10.0, 120.0, "board size"),
            (self.board.hole_square, 5.0, self.board.size - 2.0, "board hole square (must be smaller than the board)"),
            (self.board.sensor_above_pcb, 0.2, 10.0, "sensor height above the circuit board"),
            (self.board.pcb_t, 0.4, 5.0, "circuit board thickness"),
            (self.board.back_depth, 0.0, 60.0, "depth of the parts behind the board"),
            (self.board.front_part_h, 0.0, 10.0, "height of parts beside the sensor"),
            (self.board.cable_room, 0.0, 200.0, "cable room behind each board"),
            (self.gap, 0.5, 50.0, "lens-to-window gap"),
            (self.body_clear, 0.2, 10.0, "clearance round the lens"),
            (self.screw_clear, 0.2, 10.0, "clearance round the lock screws"),
            (self.seat_clear, 0.0, 2.0, "window seat clearance"),
            (self.board_clear, 0.0, 5.0, "board pocket clearance"),
            (self.datum_wall, 2.0, 12.0, "datum wall (lens thread length)"),
            (self.pod_wall, 1.0, 20.0, "pod wall"),
            (self.tube_wall, 1.0, 20.0, "board shroud wall"),
            (self.wall_min, 0.5, 30.0, "least wall between bores"),
            (self.shim, 0.0, 2.0, "nominal shim stack"),
            (self.plate_t, 2.0, 40.0, "plate thickness"),
            (self.border, 0.0, 100.0, "plate border"),
            (self.visor_len, 0.0, 100.0, "visor length"),
            (self.visor_thick, 0.8, 10.0, "visor thickness"),
            (self.visor_angle, 0.0, 300.0, "visor angle"),
            (self.field_margin_deg, 0.0, 10.0, "field margin"),
        ];
        for (v, lo, hi, name) in checks {
            if !(v.is_finite() && v >= lo && v <= hi) {
                return Err(format!("{name} must be between {} and {}", fmt_num(lo), fmt_num(hi)));
            }
        }
        if !(self.clear_margin.is_finite() && (0.0..=10.0).contains(&self.clear_margin)) {
            return Err("clear margin must be between 0 and 10 mm".into());
        }
        let w = &self.window;
        if !(ok(w.glass_od, 10.0, 150.0) && ok(w.glass_thick, 0.5, 20.0) && ok(w.ring_t, 1.0, 20.0)) {
            return Err("window glass diameter, thickness or ring thickness is out of range".into());
        }
        if !(ok(w.filter_major, 10.0, 150.0) && ok(w.filter_clear, 5.0, w.filter_major) && ok(w.filter_rim_od, w.filter_major, 160.0)) {
            return Err("filter sizes are out of range".into());
        }
        if let Some(d) = self.pupil_depth {
            if !ok(d, 0.0, self.lens.length + self.lens.flange) {
                return Err("pupil depth must be between 0 and the lens length plus its flange distance".into());
            }
        }
        if !ok(self.pad_d, 3.0, 10.0) || !ok(self.tap_d, 1.0, self.pad_d - 1.0) || !ok(self.tap_depth, 2.0, 15.0) {
            return Err("pad, tap drill or tap depth is out of range".into());
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// One camera or port

/// Positions along a camera's centre line (z in its own frame, mm; the datum
/// face is 0) and the radii that go with them.
#[derive(Clone, Debug, PartialEq)]
pub struct Stack {
    pub z_sensor: f64,
    pub z_pcb_front: f64,
    pub z_pcb_back: f64,
    pub z_pad: f64,
    pub z_wall_back: f64,
    pub z_lens_front: f64,
    pub z_win_in: f64,
    pub z_win_out: f64,
    pub z_face: f64,
    pub r_thread: f64,
    pub r_cav: f64,
    pub relief: Option<(f64, f64, f64)>,
    pub r_pod: f64,
    /// Ledge under the glass, radial width.
    pub ledge_w: f64,
    /// Thinnest part of the retaining ring at its front (glass only).
    pub ring_wall: f64,
    /// Clear opening the field needs at the window's outer face.
    pub needed_d: f64,
    /// Clear opening the design gives there.
    pub clear_d: f64,
    pub half_diag_deg: f64,
    pub visor_r0: f64,
}

#[derive(Clone, Debug)]
pub struct CamRays {
    pub tan_h: f64,
    pub tan_v: f64,
    pub front_z: f64,
    pub front_r: f64,
    /// Entrance pupil (z, radius) when its position is known.
    pub pupil: Option<(f64, f64)>,
    /// Pupil depth behind the lens front used for predictions (given, or the
    /// lens's assumed value), and whether it was assumed.
    pub depth: f64,
    pub depth_assumed: bool,
}

#[derive(Clone, Debug)]
pub struct Feature {
    pub name: String,
    pub what: String,
    pub frame: Frame,
    pub turn_deg: f64,
    pub tilt_deg: f64,
    pub solids: Vec<Node>,
    pub cuts: Vec<Node>,
    pub visor: Option<Node>,
    /// Shown in the assembly view.
    pub parts: Vec<Node>,
    /// Parts that must not touch the nose.
    pub keep_out: Vec<Node>,
    /// Separate parts in the light path (retaining ring, filter frame).
    pub obstacles: Vec<Node>,
    /// Board plus cable room, for collisions behind the plate.
    pub board_env: Option<Node>,
    pub cam: Option<CamRays>,
    pub stack: Option<Stack>,
    /// Revision 3: small bores checked at the small-wall rule.
    pub small: Vec<SmallCut>,
    /// Cuts that must also go through the visor (the fibre channel's outer end).
    pub visor_cuts: Vec<Node>,
    pub fibre: Option<FibreGeom>,
    pub heater: Option<HeaterGeom>,
    pub grating: Option<GratingGeom>,
    pub optics: Option<Optics>,
    /// The lens body this camera uses (None for ports).
    pub lens: Option<LensBody>,
    /// Revision 4: this camera's timing-light tip piece. It is in its own
    /// camera's view by design, so it is an obstacle only for the others.
    pub tip_obstacle: Option<Node>,
}

/// A small bore (fibre channel, heater seat, wire passage, bolt hole).
#[derive(Clone, Debug)]
pub struct SmallCut {
    /// Bores in the same group may touch each other ("C1 fibre", "C1 heater", "bolt B3").
    pub group: String,
    pub what: String,
    pub node: Node,
    /// The cylinder whose wall is sampled: frame, z from, z to, radius.
    pub side: (Frame, f64, f64, f64),
    /// Bores of its own camera or port that it must keep away from.
    pub avoid_own: Vec<Node>,
    /// Also check the material between it and the outside of the nose.
    pub check_outside: bool,
}

#[derive(Clone, Debug)]
pub struct FibreGeom {
    /// Direction round the camera axis (camera frame, radians from local x towards local y).
    pub phi: f64,
    /// Distance of the channel's centre line from the camera axis.
    pub r_b: f64,
    pub z_start: f64,
    pub z_lip: f64,
    /// Where the channel starts to break out through the visor's inner face.
    pub z_break: f64,
    /// Where the wall between the channel and the inside of the visor gets
    /// thinner than the small-wall rule (the start of the planned opening).
    pub z_thin: f64,
    pub start_world: V3,
    pub end_world: V3,
    pub end_local: V3,
    /// +1 when aimed towards the camera's left (looking out), -1 to its right.
    pub side: f64,
    /// Aim point as tangents (left, up) in the camera frame.
    pub aim: (f64, f64),
    pub length: f64,
    /// Visor inner face: radius at the pod face, z there, and its flare (tangent).
    pub visor_r0: f64,
    pub visor_z0: f64,
    pub visor_th: f64,
    /// Revision 4 tip piece, when fitted.
    pub tip: Option<TipGeom>,
}

/// Where the tip piece puts the light, and its parts.
#[derive(Clone, Debug)]
pub struct TipGeom {
    /// The light leaves the pipe here (camera frame), facing the lens.
    pub emitter_local: V3,
    pub emitter_world: V3,
    /// Distance of the emitter from the axis, and how far the arm reaches
    /// inwards from the fibre channel's centre.
    pub r_tip: f64,
    pub reach: f64,
    /// Pupil depth the tip was designed for.
    pub design_depth: f64,
    pub holder: Node,
    /// The holder's frame (x radially outwards along the arm, z along the camera axis).
    pub frame: Frame,
    pub z_back: f64,
}

#[derive(Clone, Debug)]
pub struct HeaterGeom {
    /// Width of the strip this seat takes (narrower than asked where there is no room).
    pub width: f64,
    pub seat_back: f64,
    pub seat_front: f64,
    pub r_in: f64,
    pub r_seat: f64,
    pub strip_len: f64,
    /// From the front of the seat to the glass's inner face.
    pub to_glass: f64,
    pub passage_r: f64,
    pub passage_z: (f64, f64),
    pub frame: Frame,
}

#[derive(Clone, Debug)]
pub struct GratingGeom {
    pub spec: GratingSpec,
    /// Shoulder the carrier sits on (= back face of the carrier).
    pub z_shoulder: f64,
    pub lip_t: f64,
    pub z_g0: f64,
    pub z_g1: f64,
    pub z_carrier_front: f64,
    pub z_lock_front: f64,
    pub carrier_od: f64,
    pub lip_r: f64,
    pub lock_in_r: f64,
    pub thread_major: f64,
    pub thread_pitch: f64,
    pub bore_r: f64,
    pub glass_od: f64,
    pub ring_major: f64,
    pub gap: f64,
}

fn cam_frame(turn: f64, tilt: f64, x: f64, z: f64) -> Frame {
    // (left, up, forward) is right-handed; (right, up, forward) would be a
    // mirror image, which OpenSCAD's multmatrix should not be given.
    let (r, u, f) = layout::frame(turn * DEG, tilt * DEG);
    Frame { o: V3::new(x, 0.0, z), ex: r * -1.0, ey: u, ez: f }
}

/// Where to put a camera's fibre: 0 = on the side away from the middle of
/// the unit (as asked), 1 = top centre, 2 = the other side.
#[allow(clippy::too_many_arguments)]
fn camera_feature(name: &str, what: &str, turn: f64, tilt: f64, at: (f64, f64), optics: &Optics, p: &NoseParams, grating: Option<&GratingSpec>, fibre_choice: u8) -> Result<Feature> {
    camera_feature_with(name, what, turn, tilt, at, optics, p, grating, fibre_choice, &p.lens, p.pupil_depth)
}

/// As `camera_feature`, with this camera's own lens body and pupil depth.
#[allow(clippy::too_many_arguments)]
fn camera_feature_with(
    name: &str,
    what: &str,
    turn: f64,
    tilt: f64,
    at: (f64, f64),
    optics: &Optics,
    p: &NoseParams,
    grating: Option<&GratingSpec>,
    fibre_choice: u8,
    lens: &LensBody,
    pupil_depth: Option<f64>,
) -> Result<Feature> {
    let f = cam_frame(turn, tilt, at.0, at.1);
    let b = &p.board;
    let mut w = p.window.clone();
    let half_d = optics.tan_half_d().atan() / DEG;
    // The view check widens the field by the margin on each axis, which makes
    // the corners a little wider than the diagonal plus the margin: use the
    // wider of the two, or the corner rays graze the retaining ring (this
    // stopped a known pupil depth working with the glass window).
    let m = p.field_margin_deg * DEG;
    let th = ((half_d + p.field_margin_deg) * DEG).tan().max((optics.tan_half_h().atan() + m).tan().hypot((optics.tan_half_v().atan() + m).tan()));
    let front_r = lens.front_clear_d / 2.0;
    let l = lens.length;
    // Radius of the light bundle (plus margins) at distance z along the axis.
    let pupil = pupil_depth.and_then(|d| optics.lens.aperture_mm().map(|a| (l - d, a / 2.0)));
    let (depth, depth_assumed) = match pupil_depth {
        Some(d) => (d, false),
        None => (lens.assumed_pupil, true),
    };
    let env = |z: f64| {
        let a = front_r + p.clear_margin + (z - l).max(0.0) * th;
        match pupil {
            Some((zp, rp)) => a.min(rp + p.clear_margin + (z - zp).max(0.0) * th),
            None => a,
        }
    };

    let z_sensor = -lens.flange;
    let z_pcb_front = z_sensor - b.sensor_above_pcb;
    let z_pcb_back = z_pcb_front - b.pcb_t;
    let z_pad = z_pcb_front + p.shim;
    let z_wall_back = -p.datum_wall;
    if z_pad >= z_wall_back - 2.0 {
        return Err("the board would sit inside the datum wall; make the datum wall thinner".into());
    }
    let r_lens_cav = lens.body_d / 2.0 + p.body_clear;

    // Grating stack (spectral camera only), front of the lens forwards:
    // shoulder, carrier (lip, grating), lock ring, 1 mm, window.
    // With a short lens there is no room for the window heater behind the
    // carrier's shoulder (it would cut into the datum wall), so the heater
    // goes in front of the lock ring, just behind the glass, instead.
    // With a short lens there is little room for the window heater behind
    // the carrier's shoulder (it must not cut into the datum wall): a
    // narrower strip goes there if at least 4 mm fits; otherwise the heater
    // goes in front of the lock ring, just behind the glass.
    let room_behind = l + 0.5 - p.small_wall - 0.3 - 0.2;
    let (heater_front, strip_w) = match (&p.heater, grating) {
        (Some(h), Some(_)) if room_behind < h.width => {
            if room_behind >= 4.0 {
                (false, room_behind)
            } else {
                (true, h.width)
            }
        }
        (Some(h), _) => (false, h.width),
        _ => (false, 0.0),
    };
    let gd_groove = if p.fit_check { 0.0 } else { 0.75 * p.oring_cs };
    let gz = grating.map(|g| {
        let z_sh = l + 0.5;
        let lip_t = 1.0;
        let z_g0 = z_sh + lip_t;
        let z_g1 = z_g0 + g.thick;
        let z_cf = z_g1 + 0.1;
        let z_lf = z_cf + 2.5;
        let z_wi = match (&p.heater, heater_front) {
            (Some(h), true) => z_lf + 0.5 + p.small_wall + h.width + 0.2 + p.small_wall + gd_groove,
            _ => z_lf + 1.0,
        };
        (z_sh, lip_t, z_g0, z_g1, z_cf, z_lf, z_wi)
    });
    let z_win_in = match gz {
        Some(s) => s.6,
        None => l + p.gap,
    };
    let r_thread = if p.fit_check { lens.thread_major / 2.0 + 0.3 } else { internal_minor(lens.thread_major, lens.thread_pitch) / 2.0 };
    let (r_cav, z_cav_end) = match gz {
        Some(s) => (r_lens_cav.max(env(s.0)), s.0),
        None => (r_lens_cav.max(env(z_win_in)), z_win_in),
    };
    // Grating bore: carrier sliding fit, lock-ring thread drawn at its minor diameter.
    let gbore = match (grating, gz) {
        (Some(g), Some(s)) => {
            let r_need = env(z_win_in);
            let carrier_req = (2.0 * (r_cav + 0.75)).max(2.0 * g.outer_r() + 3.0);
            let major = (carrier_req + 1.0).max(2.0 * r_need + 0.6).ceil();
            let pitch = 0.5;
            let minor = internal_minor(major, pitch);
            let carrier_od = minor - 0.3;
            let r_gb = if p.fit_check { major / 2.0 + 0.3 } else { minor / 2.0 };
            let lock_in_r = g.outer_r() + 0.3;
            if lock_in_r > carrier_od / 2.0 - 1.0 {
                return Err("the grating is too large for its carrier ring".into());
            }
            Some((major, pitch, minor, carrier_od, r_gb, lock_in_r, s))
        }
        _ => None,
    };
    // Opening under the glass: the lens cavity, or (with a grating) wide
    // enough for the lock ring to pass in from the front.
    let r_open = match gbore {
        Some(gb) => gb.0 / 2.0 + 0.1,
        None => r_cav,
    };
    if gbore.is_some() && !p.fit_check {
        let gw = 1.35 * p.oring_cs;
        if w.glass_od / 2.0 - r_open < gw + 1.0 {
            // The spectral camera's window grows to the next 5 mm glass size.
            w.glass_od = (2.0 * (r_open + gw + 1.0) / 5.0).ceil() * 5.0;
            w.ring_major = w.glass_od + 2.0;
        }
    }
    let relief = {
        let r = lens.screw_r + p.screw_clear;
        if r > r_cav + 0.01 {
            let lo = lens.screw_zone.0.max(0.0);
            let hi = (lens.screw_zone.1 + p.datum_wall).min(z_win_in - 1.0).min(gz.map(|s| s.0 - 1.0).unwrap_or(f64::INFINITY));
            if hi > lo {
                Some((lo, hi, r))
            } else {
                None
            }
        } else {
            None
        }
    };
    let mut cuts = Vec::new();
    let mut parts = Vec::new();
    let mut keep_out = Vec::new();
    let mut obstacles = Vec::new();
    // Bores the heater seat and its wire passage must keep away from.
    let mut avoid_heater = Vec::new();

    // Board pocket with four pads.
    let hp = b.size / 2.0 + p.board_clear;
    let hs = b.hole_square / 2.0;
    let pads: Vec<Node> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .iter()
        .map(|&(sx, sy)| Node::cyl(f.moved(V3::new(sx * hs, sy * hs, 0.0)), z_pad, z_wall_back + 0.2, p.pad_d / 2.0))
        .collect();
    cuts.push(
        Node::diff(Node::cuboid(f, V3::new(-hp, -hp, z_pcb_back - 1.5), V3::new(hp, hp, z_wall_back)), pads)
            .note("board pocket, open to the back; four pads at the board's corner holes"),
    );
    for &(sx, sy) in &[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let tap = Node::cyl(f.moved(V3::new(sx * hs, sy * hs, 0.0)), z_pad - 0.05, z_pad + p.tap_depth, p.tap_d / 2.0);
        avoid_heater.push(tap.clone());
        cuts.push(tap);
    }
    let thread = Node::cyl(f, z_wall_back - 0.05, 0.05, r_thread).note(&if p.fit_check {
        "lens bore (fit check: plain, no thread)".to_string()
    } else if (lens.thread_major - C_MOUNT_MAJOR_MM).abs() < 1e-9 {
        "lens thread: drawn at the minor diameter; CUT 1\"-32 UN-2B HERE".to_string()
    } else {
        format!("lens thread: drawn at the minor diameter; CUT {} HERE", lens.thread_name)
    });
    avoid_heater.push(thread.clone());
    cuts.push(thread);
    cuts.push(Node::cyl(f, 0.0, z_cav_end + 0.01, r_cav).note("lens cavity; its back is the datum face for the lens flange"));
    if let Some((lo, hi, r)) = relief {
        cuts.push(Node::cyl(f, lo, hi, r).note("relief for the lens lock screws as the lens is screwed in"));
    }
    if let Some((major, pitch, _minor, _cod, r_gb, _lir, s)) = gbore {
        let g_end = if heater_front { s.5 + 0.5 } else { z_win_in + 0.01 };
        if heater_front {
            let plain = Node::cyl(f, s.5 + 0.49, z_win_in + 0.01, major / 2.0 + 0.1).note("plain bore in front of the lock-ring thread, at the thread's outside diameter, so the lock ring passes in; the window heater strip lies here");
            cuts.push(plain);
        }
        let gcut = Node::cyl(f, s.0, g_end, r_gb).note(&if p.fit_check {
            "grating carrier bore (fit check: plain)".to_string()
        } else {
            format!(
                "grating carrier bore, drawn at the minor diameter of its lock-ring thread; its back is the shoulder the carrier sits on. CUT M{} x {} HERE from {:.1} to {:.1} mm along the axis",
                fmt_num(major),
                fmt_num(pitch),
                s.4 - 0.5,
                s.5 + 0.5
            )
        });
        avoid_heater.push(gcut.clone());
        cuts.push(gcut);
    }

    // Window seat.
    let (z_win_out, z_face, ledge_w, ring_wall, clear_d, open_r, rim_r);
    let mut groove_depth = 0.0;
    match w.kind {
        WindowKind::Glass => {
            let r_seat = w.glass_od / 2.0 + p.seat_clear;
            z_win_out = z_win_in + w.glass_thick;
            let r_ring = if p.fit_check { w.ring_major / 2.0 + 0.3 } else { internal_minor(w.ring_major, w.ring_pitch) / 2.0 };
            if r_ring < r_seat + 0.1 {
                return Err("the retaining ring thread is not larger than the glass; choose a larger ring".into());
            }
            z_face = z_win_out + w.ring_t + 0.5;
            ledge_w = w.glass_od / 2.0 - r_open;
            let ring_in0 = env(z_win_out);
            let ring_in1 = env(z_win_out + w.ring_t);
            ring_wall = r_ring - ring_in1;
            clear_d = 2.0 * r_open;
            open_r = r_ring;
            rim_r = 0.0;
            let gw = 1.35 * p.oring_cs;
            let gd = 0.75 * p.oring_cs;
            if !p.fit_check {
                if ledge_w < gw + 1.0 {
                    return Err(format!(
                        "the {} mm glass leaves only a {:.1} mm ledge round a {:.1} mm lens cavity, too narrow for an O-ring. Use a larger window or a smaller lens",
                        fmt_num(w.glass_od),
                        ledge_w,
                        2.0 * r_open
                    ));
                }
                let g0 = r_open + (ledge_w - gw) / 2.0;
                let groove = Node::diff(Node::cyl(f, z_win_in - gd, z_win_in + 0.01, g0 + gw), vec![Node::cyl(f, z_win_in - gd - 0.1, z_win_in + 0.1, g0)]).note("O-ring groove in the ledge under the glass");
                avoid_heater.push(groove.clone());
                cuts.push(groove);
                groove_depth = gd;
            } else if ledge_w < 1.0 {
                return Err("the window glass has no ledge to sit on; use a larger window".into());
            }
            let seat = Node::cyl(f, z_win_in, z_win_out + 0.01, r_seat).note("window glass seat (ledge)");
            avoid_heater.push(seat.clone());
            cuts.push(seat);
            let ring_bore = Node::cyl(f, z_win_out, z_face + 1.0, r_ring).note(&if p.fit_check {
                "retaining ring bore (fit check: plain)".to_string()
            } else if (w.ring_major - 52.0).abs() < 1e-9 {
                "retaining ring: drawn at the minor diameter; CUT the ring thread HERE".to_string()
            } else {
                format!("retaining ring: drawn at the minor diameter; CUT M{} x {} HERE (this window is larger than the others)", fmt_num(w.ring_major), fmt_num(w.ring_pitch))
            });
            avoid_heater.push(ring_bore.clone());
            cuts.push(ring_bore);
            let glass = Node::cyl(f, z_win_in, z_win_out, w.glass_od / 2.0).colored("lightblue");
            let ring = Node::diff(
                Node::cyl(f, z_win_out, z_win_out + w.ring_t, r_ring),
                vec![Node::cone(f, z_win_out - 0.01, z_win_out + w.ring_t + 0.01, ring_in0, ring_in1)],
            );
            parts.push(glass);
            parts.push(ring.clone().colored("silver"));
            keep_out.push(Node::cyl(f, z_win_in + 0.05, z_win_out - 0.05, w.glass_od / 2.0 - 0.05));
            keep_out.push(Node::diff(
                Node::cyl(f, z_win_out + 0.05, z_win_out + w.ring_t - 0.05, r_ring - 0.05),
                vec![Node::cone(f, z_win_out - 0.01, z_win_out + w.ring_t + 0.01, ring_in0, ring_in1)],
            ));
            obstacles.push(ring);
        }
        WindowKind::Filter => {
            let r_ft = if p.fit_check { w.filter_major / 2.0 + 0.3 } else { internal_minor(w.filter_major, w.filter_pitch) / 2.0 };
            if r_cav > r_ft - 0.5 {
                return Err(format!(
                    "the lens cavity ({:.1} mm) is too wide for a {} mm filter thread; use the 50 mm glass window",
                    2.0 * r_cav,
                    fmt_num(w.filter_major)
                ));
            }
            z_win_out = z_win_in + w.filter_thread_len;
            z_face = z_win_out;
            ledge_w = r_ft - r_cav;
            let rc = w.filter_clear / 2.0;
            rim_r = w.filter_rim_od / 2.0;
            ring_wall = f64::INFINITY;
            clear_d = w.filter_clear;
            open_r = r_ft;
            let ft = Node::cyl(f, z_win_in, z_face + 1.0, r_ft).note(if p.fit_check {
                "filter bore (fit check: plain)"
            } else {
                "filter thread: drawn at the minor diameter; CUT M46 x 0.75 HERE"
            });
            avoid_heater.push(ft.clone());
            cuts.push(ft);
            let frame_part = Node::union(vec![
                Node::tube(f, z_win_in, z_face, rc, r_ft),
                Node::tube(f, z_face, z_face + w.filter_rim_h, rc, rim_r),
            ]);
            parts.push(frame_part.clone().colored("silver"));
            parts.push(Node::cyl(f, z_face + 1.0, z_face + 3.0, rc + 0.5).colored("lightblue"));
            keep_out.push(Node::union(vec![
                Node::tube(f, z_win_in + 0.05, z_face - 0.05, rc, r_ft - 0.05),
                Node::tube(f, z_face + 0.05, z_face + w.filter_rim_h, rc, rim_r),
            ]));
            obstacles.push(frame_part);
        }
    }
    let needed_d = match w.kind {
        WindowKind::Glass => 2.0 * env(z_win_out),
        WindowKind::Filter => 2.0 * env(z_face + w.filter_rim_h),
    };
    if w.kind == WindowKind::Filter && needed_d > w.filter_clear + 0.2 * p.clear_margin {
        return Err(format!(
            "the {} mm filter's clear aperture ({} mm) is smaller than the {:.1} mm the {} view needs at the filter's front (assuming light can fill the whole lens front). Use the 50 mm glass window, or give --pupil-depth if the lens's entrance pupil position is known",
            fmt_num(w.filter_major),
            fmt_num(w.filter_clear),
            needed_d,
            lens.name
        ));
    }
    let visor_r0 = (env(z_face) + 0.5).max(open_r + 0.5).max(rim_r + 0.5);
    let big_bore = [r_thread, r_cav, relief.map(|x| x.2).unwrap_or(0.0), open_r, gbore.map(|g| g.4).unwrap_or(0.0)].iter().cloned().fold(0.0, f64::max);
    let r_pod = (big_bore + p.pod_wall).max(visor_r0 + p.visor_thick + 0.4).max(rim_r + 1.0);

    // Solids: the pod, and a round light shroud round the board pocket.
    let r_shroud = hp * std::f64::consts::SQRT_2 + p.tube_wall;
    let mut solids = vec![
        Node::cyl(f, z_wall_back, z_face, r_pod).note(&format!("{name}: pod")),
        Node::cyl(f, z_pcb_back, z_wall_back + 0.5, r_shroud).note(&format!("{name}: light shroud round the board")),
    ];

    // Visor over the upper part of the window, flared to follow the field.
    let visor_z0 = z_face - 0.5;
    let visor = if p.visor_len > 0.0 {
        let z0 = visor_z0;
        let z1 = z_face + p.visor_len;
        let r_in0 = visor_r0;
        let r_in1 = visor_r0 + (z1 - z0) * th;
        let outer = Node::cone(f, z0, z1, r_in0 + p.visor_thick, r_in1 + p.visor_thick);
        let inner = Node::cone(f, z0 - 0.1, z1 + 0.1, r_in0 - 0.1 * th, r_in1 + 0.1 * th);
        let reach = ((p.visor_angle - 180.0) / 2.0 * DEG).sin();
        let ycut = -(r_in1 + p.visor_thick + 1.0) * reach.max(-1.0);
        let big = r_in1 + p.visor_thick + 5.0;
        let half = Node::cuboid(f, V3::new(-big, ycut.min(big - 1.0), z0 - 1.0), V3::new(big, big, z1 + 1.0));
        Some(Node::inter(vec![Node::diff(outer, vec![inner]), half]).note(&format!("{name}: rain-and-sun visor")))
    } else {
        None
    };

    // Lens and board, for the assembly view and the collision checks.
    parts.push(
        Node::union(vec![
            Node::cyl(f, 0.0, l, lens.body_d / 2.0),
            Node::cyl(f, -lens.rear, 0.0, lens.thread_major / 2.0 - 0.6),
        ])
        .colored("darkorange"),
    );
    let sw = optics.sensor.width_mm() / 2.0 + 1.0;
    let sh = optics.sensor.height_mm() / 2.0 + 1.0;
    parts.push(Node::cuboid(f, V3::new(-b.size / 2.0, -b.size / 2.0, z_pcb_back), V3::new(b.size / 2.0, b.size / 2.0, z_pcb_front)).colored("green"));
    parts.push(Node::cuboid(f, V3::new(-sw, -sh, z_pcb_front), V3::new(sw, sh, z_sensor)).colored("black"));
    parts.push(
        Node::cuboid(f, V3::new(-b.size / 2.0 + 1.0, -b.size / 2.0 + 1.0, z_pcb_back - b.back_depth), V3::new(b.size / 2.0 - 1.0, b.size / 2.0 - 1.0, z_pcb_back))
            .colored("darkgreen"),
    );
    keep_out.push(Node::cyl(f, 0.05, l, lens.body_d / 2.0 - 0.05));
    if lens.screw_r > 0.0 {
        let lo = lens.screw_zone.0.max(0.05);
        keep_out.push(Node::cyl(f, lo, lens.screw_zone.1 + p.datum_wall, lens.screw_r));
    }
    let hb = b.size / 2.0 - 0.05;
    keep_out.push(Node::cuboid(f, V3::new(-hb, -hb, z_pcb_back + 0.05), V3::new(hb, hb, z_pcb_front - 0.05)));
    keep_out.push(Node::cuboid(f, V3::new(-hb, -hb, z_pcb_back - b.back_depth - b.cable_room), V3::new(hb, hb, z_pcb_back - 0.05)));
    let board_env = Node::cuboid(f, V3::new(-b.size / 2.0, -b.size / 2.0, z_pcb_back - b.back_depth - b.cable_room), V3::new(b.size / 2.0, b.size / 2.0, z_pcb_front));

    // Grating carrier, grating and lock ring (separate parts).
    let grating_geom = match (grating, gbore) {
        (Some(g), Some((major, pitch, _minor, carrier_od, r_gb, lock_in_r, s))) => {
            let (z_sh, lip_t, z_g0, z_g1, z_cf, z_lf, _) = s;
            let lip_r = g.clear_r();
            let (pocket, plate_part) = match g.shape {
                GratingShape::Square(a) => (
                    Node::cuboid(f, V3::new(-a / 2.0 - 0.1, -a / 2.0 - 0.1, z_g0), V3::new(a / 2.0 + 0.1, a / 2.0 + 0.1, z_cf + 0.1)),
                    Node::cuboid(f, V3::new(-a / 2.0, -a / 2.0, z_g0), V3::new(a / 2.0, a / 2.0, z_g1)),
                ),
                GratingShape::Round(d) => (Node::cyl(f, z_g0, z_cf + 0.1, d / 2.0 + 0.1), Node::cyl(f, z_g0, z_g1, d / 2.0)),
            };
            let carrier = Node::diff(Node::cyl(f, z_sh, z_cf, carrier_od / 2.0), vec![Node::cyl(f, z_sh - 0.1, z_g0 + 0.01, lip_r), pocket]);
            parts.push(carrier.colored("dimgray"));
            parts.push(plate_part.colored("violet"));
            parts.push(Node::tube(f, z_cf, z_lf, lock_in_r, carrier_od / 2.0).colored("silver"));
            keep_out.push(Node::cyl(f, z_sh + 0.05, z_lf - 0.05, carrier_od / 2.0 - 0.05));
            Some(GratingGeom {
                spec: g.clone(),
                z_shoulder: z_sh,
                lip_t,
                z_g0,
                z_g1,
                z_carrier_front: z_cf,
                z_lock_front: z_lf,
                carrier_od,
                lip_r,
                lock_in_r,
                thread_major: major,
                thread_pitch: pitch,
                bore_r: r_gb,
                glass_od: w.glass_od,
                ring_major: w.ring_major,
                gap: z_win_in - l,
            })
        }
        _ => None,
    };

    let mut small = Vec::new();
    // Window heater seat, and its wire passage to the back.
    let heater = p.heater.as_ref().map(|h| {
        let seat_front = match gz {
            Some(_) if heater_front => z_win_in - groove_depth - p.small_wall,
            Some(s) => s.0 - p.small_wall,
            None => z_win_in - groove_depth - p.small_wall,
        };
        let seat_back = seat_front - strip_w - 0.2;
        let r_bore_here = match gbore {
            Some(gb) if heater_front => gb.0 / 2.0 + 0.1,
            _ => r_cav,
        };
        let r_seat = r_bore_here + h.thick + 0.1;
        let wire_r = h.wire_d / 2.0;
        // In front of the lock ring the passage must also pass the threaded
        // carrier bore behind the seat with the small-wall rule.
        let passage_r = match gbore {
            Some(gb) if heater_front => (r_seat + wire_r - 1.0).max(gb.4 + p.small_wall + wire_r + 0.05),
            // A small lens: the passage would come out inside the board
            // pocket, behind the board; keep it beside the pocket instead.
            _ if r_seat - 1.0 < hp => hp + p.small_wall + wire_r,
            _ => r_seat + wire_r - 1.0,
        };
        // Straight down in the camera's own frame (6 o'clock), beside the board pocket wall.
        let fp = f.moved(V3::new(0.0, -passage_r, 0.0));
        let pz = (z_pcb_back - 1.6, (seat_back + seat_front) / 2.0);
        let seat0 = Node::cyl(f, seat_back, seat_front, r_seat);
        // Where the passage stands off the seat, a notch joins them.
        let seat = if passage_r - wire_r > r_seat - 0.05 {
            Node::union(vec![seat0, Node::cuboid(f, V3::new(-wire_r, -(passage_r + 0.1), seat_back), V3::new(wire_r, -(r_seat - 0.2), seat_front))])
        } else {
            seat0
        }
        .note(&format!("{name}: window heater seat ({} mm strip, {} mm thick)", fmt_num(strip_w), fmt_num(h.thick)));
        let passage = Node::cyl(fp, pz.0, pz.1, wire_r).note(&format!("{name}: heater wire passage, from the seat to the back (inside the seal)"));
        small.push(SmallCut {
            group: format!("{name} heater"),
            what: "heater seat".into(),
            node: seat.clone(),
            side: (f, seat_back, seat_front, r_seat),
            avoid_own: avoid_heater.clone(),
            check_outside: true,
        });
        small.push(SmallCut {
            group: format!("{name} heater"),
            what: "heater wire passage".into(),
            node: passage,
            side: (fp, pz.0 + 2.5, pz.1, wire_r),
            avoid_own: avoid_heater.clone(),
            check_outside: true,
        });
        parts.push(Node::tube(f, seat_back + 0.1, seat_back + 0.1 + strip_w, r_seat - h.thick, r_seat).colored("orangered"));
        HeaterGeom {
            width: strip_w,
            seat_back,
            seat_front,
            r_in: r_bore_here,
            r_seat,
            strip_len: 2.0 * std::f64::consts::PI * (r_seat - h.thick / 2.0),
            to_glass: z_win_in - seat_front,
            passage_r,
            passage_z: pz,
            frame: f,
        }
    });

    // Timing-light fibre channel: straight, parallel to the camera axis, from
    // the back of the plate to the inner lip of the visor.
    let mut visor_cuts = Vec::new();
    let fibre = match &p.fibre {
        Some(fb) if p.visor_len > 0.0 => {
            let outer = if at.0 > 1e-6 { -1.0 } else { 1.0 };
            let (side, across) = match fibre_choice {
                1 => (outer, 0.0),
                2 => (-outer, fb.across),
                _ => (outer, fb.across),
            };
            let lx = side * across * optics.tan_half_h();
            let ly = optics.tan_half_v() * (1.0 - 2.0 * fb.row);
            let phi = ly.atan2(lx);
            let r_in = |z: f64| visor_r0 + (z - visor_z0) * th;
            let z_lip = z_face + p.visor_len;
            let br = fb.bore_d / 2.0;
            let cbr = fb.cb_d / 2.0;
            let r_b = r_in(z_lip) - br - 0.3;
            let z_break = visor_z0 + (r_b - br - visor_r0) / th;
            // Beyond this the wall between the channel and the inside of the
            // visor is thinner than the small-wall rule: the channel is
            // starting to open out at the lip, as planned.
            let z_thin = (visor_z0 + (r_b - br - p.small_wall * (1.0 + th * th).sqrt() - visor_r0) / th).min(z_break - fb.cb_depth);
            let (sp, cp) = phi.sin_cos();
            let u = f.ex * cp + f.ey * sp;
            let t = f.ex * (-sp) + f.ey * cp;
            let fr = Frame { o: f.o, ex: u, ey: t, ez: f.ez };
            let fbf = fr.moved(V3::new(r_b, 0.0, 0.0));
            let ezy = f.ez.y.max(1e-6);
            let z_back = (-p.plate_t - fbf.o.y) / ezy;
            let slope = (1.0 - ezy * ezy).max(0.0).sqrt() / ezy;
            let z_start = z_back - (cbr.max(br) + 0.5) * slope - 1.0;
            let z_mid = (-p.plate_t * 0.5 - fbf.o.y) / ezy;
            let rr = br.max(cbr) + p.small_wall;
            let bore = Node::cyl(fbf, z_start, z_lip + 1.0, br).note(&format!("{name}: timing-light fibre channel, {} mm", fmt_num(fb.bore_d)));
            let cb = Node::cyl(fbf, z_break - fb.cb_depth, z_lip + 1.0, cbr).note(&format!("{name}: counterbore at the fibre's outer end, filled with adhesive to seal it"));
            let light = Node::cone(f, visor_z0 - 0.1, z_lip + 0.1, r_in(visor_z0 - 0.1), r_in(z_lip + 0.1));
            let rib = Node::diff(
                Node::union(vec![Node::cyl(fbf, z_mid, z_lip, rr), Node::cuboid(fr, V3::new(r_pod - 1.0, -rr, z_mid), V3::new(r_b, rr, z_lip))]),
                vec![light],
            )
            .note(&format!("{name}: rib carrying the fibre channel"));
            solids.push(rib);
            let mut avoid = cuts.clone();
            avoid.extend(small.iter().map(|s| s.node.clone()));
            small.push(SmallCut {
                group: format!("{name} fibre"),
                what: "fibre channel".into(),
                node: bore.clone(),
                side: (fbf, z_start, z_thin, br),
                avoid_own: avoid.clone(),
                check_outside: true,
            });
            small.push(SmallCut {
                group: format!("{name} fibre"),
                what: "fibre counterbore".into(),
                node: cb.clone(),
                side: (fbf, z_break - fb.cb_depth, z_break, cbr),
                avoid_own: avoid,
                check_outside: false,
            });
            visor_cuts.push(bore.clone());
            visor_cuts.push(cb.clone());
            parts.push(Node::cyl(fbf, z_back, z_lip, fb.fibre_d / 2.0).colored("gold"));
            let end_local = V3::new(r_b * cp, r_b * sp, z_lip);
            // Revision 4: the tip piece. Its emitter sits on the line from the
            // entrance pupil to the aim point, at the plane of the visor lip.
            let tip = match &p.tip {
                Some(ts) => {
                    let zp = l - depth;
                    let r_tip = lx.hypot(ly) * (z_lip - zp);
                    if r_tip > r_b - ts.pipe_w {
                        return Err(format!("{name}: the timing-light tip would not reach inwards from the visor (aim point too close to the edge)"));
                    }
                    let pw = ts.pipe_w / 2.0;
                    let aw = pw + ts.arm_wall;
                    let x_out = r_b + 7.0;
                    // Mounting pad on the visor end, cut back from the light like the rib.
                    let pad = Node::diff(
                        Node::cuboid(fr, V3::new(r_b - 1.0, -ts.pad_w / 2.0, z_lip - ts.pad_len), V3::new(x_out, ts.pad_w / 2.0, z_lip)),
                        vec![Node::cone(f, visor_z0 - 0.1, z_lip + 0.1, r_in(visor_z0 - 0.1), r_in(z_lip + 0.1))],
                    )
                    .note(&format!("{name}: pad on the visor end for the timing-light tip piece"));
                    solids.push(pad);
                    let mut avoid_tip = vec![bore.clone(), cb.clone()];
                    avoid_tip.extend(cuts.iter().cloned());
                    for sy in [-1.0, 1.0] {
                        let hf = fr.moved(V3::new(r_b + 4.0, sy * 4.0, 0.0));
                        let hole = Node::cyl(hf, z_lip - ts.screw_depth, z_lip + 0.5, ts.screw_tap_d / 2.0).note(&format!("{name}: M2 tapped hole for the tip piece ({} mm tap drill, {} mm deep)", fmt_num(ts.screw_tap_d), fmt_num(ts.screw_depth)));
                        small.push(SmallCut {
                            group: format!("{name} tip"),
                            what: "tip-piece screw hole".into(),
                            node: hole.clone(),
                            // The mouth of the hole is open at the end face by design.
                            side: (hf, z_lip - ts.screw_depth, z_lip - p.small_wall - 0.1, ts.screw_tap_d / 2.0),
                            avoid_own: avoid_tip.clone(),
                            check_outside: true,
                        });
                        visor_cuts.push(hole);
                    }
                    let holder = tip_holder(&fr, r_tip, x_out, z_lip, ts);
                    parts.push(holder.clone().colored("dimgray"));
                    parts.push(Node::cuboid(fr, V3::new(r_tip - pw, -pw, z_lip + 0.3), V3::new(r_b + pw, pw, z_lip + 0.3 + ts.pipe_w)).colored("cyan"));
                    keep_out.push(Node::cuboid(fr, V3::new(r_tip - pw - 0.45, -aw + 0.05, z_lip + 0.1), V3::new(x_out - 0.05, aw - 0.05, z_lip + ts.arm_t - 0.05)));
                    let em = V3::new(r_tip * cp, r_tip * sp, z_lip);
                    Some(TipGeom { emitter_local: em, emitter_world: f.to_world(em), r_tip, reach: r_b - r_tip, design_depth: depth, holder, frame: fr, z_back: z_lip })
                }
                None => None,
            };
            Some(FibreGeom {
                phi,
                r_b,
                z_start,
                z_lip,
                z_break,
                z_thin,
                start_world: fbf.to_world(V3::new(0.0, 0.0, z_back)),
                end_world: f.to_world(end_local),
                end_local,
                side,
                aim: (lx, ly),
                length: z_lip - z_back,
                visor_r0,
                visor_z0,
                visor_th: th,
                tip,
            })
        }
        _ => None,
    };
    // The heater check also has to keep clear of the fibre channel.
    if fibre.is_some() {
        let fnodes: Vec<Node> = small.iter().filter(|s| s.group.ends_with("fibre")).map(|s| s.node.clone()).collect();
        for s in small.iter_mut().filter(|s| s.group.ends_with("heater")) {
            s.avoid_own.extend(fnodes.iter().cloned());
        }
    }

    let tip_obstacle = fibre.as_ref().and_then(|g| g.tip.as_ref()).map(|t| t.holder.clone());
    Ok(Feature {
        name: name.to_string(),
        what: what.to_string(),
        frame: f,
        turn_deg: turn,
        tilt_deg: tilt,
        solids,
        cuts,
        visor,
        parts,
        keep_out,
        obstacles,
        board_env: Some(board_env),
        cam: Some(CamRays { tan_h: optics.tan_half_h(), tan_v: optics.tan_half_v(), front_z: l, front_r, pupil, depth, depth_assumed }),
        stack: Some(Stack {
            z_sensor,
            z_pcb_front,
            z_pcb_back,
            z_pad,
            z_wall_back,
            z_lens_front: l,
            z_win_in,
            z_win_out,
            z_face,
            r_thread,
            r_cav,
            relief,
            r_pod,
            ledge_w,
            ring_wall,
            needed_d,
            clear_d,
            half_diag_deg: half_d,
            visor_r0,
        }),
        small,
        visor_cuts,
        fibre,
        heater,
        grating: grating_geom,
        optics: Some(optics.clone()),
        lens: Some(lens.clone()),
        tip_obstacle,
    })
}

/// The tip piece's holder: an arm across the end of the visor carrying the
/// light pipe, and a plate over the mounting pad. `fr` has x radially
/// outwards along the arm, y across it and z along the camera axis.
pub fn tip_holder(fr: &Frame, r_tip: f64, x_out: f64, z_back: f64, ts: &TipSpec) -> Node {
    let aw = ts.pipe_w / 2.0 + ts.arm_wall;
    // The arm stops just past the pipe's exit face (0.5 mm of wall), so as
    // little as possible of it hangs in front of the lens beyond the light.
    Node::union(vec![
        Node::cuboid(*fr, V3::new(r_tip - ts.pipe_w / 2.0 - 0.5, -aw, z_back), V3::new(x_out, aw, z_back + ts.arm_t)),
        Node::cuboid(*fr, V3::new(x_out - 8.0, -ts.pad_w / 2.0, z_back), V3::new(x_out, ts.pad_w / 2.0, z_back + ts.arm_t)),
    ])
    .note("timing-light tip piece (separate part)")
}

fn port_feature(x: &ExtraPort, at: (f64, f64), p: &NoseParams) -> Feature {
    let f = cam_frame(x.turn_deg, x.tilt_deg, at.0, at.1);
    let z_back = -p.plate_t - 1.0;
    let z_face = p.port_len;
    let mut cuts = Vec::new();
    let mut parts = Vec::new();
    let mut keep_out = Vec::new();
    let mut small = Vec::new();
    let mut heater = None;
    let (r_pod, what) = match x.kind {
        ExtraKind::Window(d) => {
            let od = d + 4.0;
            let r_seat = od / 2.0 + p.seat_clear;
            let t = 2.0;
            cuts.push(Node::cyl(f, z_back - 1.0, z_face + 0.1, d / 2.0).note(&format!("{}: clear opening", x.name)));
            let seat = Node::cyl(f, z_face - t - 0.5, z_face + 1.0, r_seat).note(&format!("{}: window seat (glass bonded in with neutral-cure silicone)", x.name));
            cuts.push(seat.clone());
            parts.push(Node::cyl(f, z_face - t - 0.5, z_face - 0.5, od / 2.0).colored("lightblue"));
            keep_out.push(Node::cyl(f, z_face - t - 0.45, z_face - 0.55, od / 2.0 - 0.05));
            if let Some(h) = &p.heater {
                let glass_back = z_face - t - 0.5;
                let seat_front = glass_back - p.small_wall;
                let seat_back = seat_front - h.width - 0.2;
                let rs = d / 2.0 + h.thick + 0.1;
                let wire_r = h.wire_d / 2.0;
                let passage_r = rs + wire_r - 1.0;
                let fp = f.moved(V3::new(0.0, -passage_r, 0.0));
                let pz = (z_back - 1.0, (seat_back + seat_front) / 2.0);
                small.push(SmallCut {
                    group: format!("{} heater", x.name),
                    what: "heater seat".into(),
                    node: Node::cyl(f, seat_back, seat_front, rs).note(&format!("{}: window heater seat", x.name)),
                    side: (f, seat_back, seat_front, rs),
                    avoid_own: vec![seat.clone()],
                    check_outside: true,
                });
                small.push(SmallCut {
                    group: format!("{} heater", x.name),
                    what: "heater wire passage".into(),
                    node: Node::cyl(fp, pz.0, pz.1, wire_r).note(&format!("{}: heater wire passage, along the opening to the back", x.name)),
                    side: (fp, pz.0 + 2.5, pz.1, wire_r),
                    avoid_own: vec![seat],
                    check_outside: true,
                });
                parts.push(Node::tube(f, seat_back + 0.1, seat_back + 0.1 + h.width, rs - h.thick, rs).colored("orangered"));
                heater = Some(HeaterGeom {
                    width: h.width,
                    seat_back,
                    seat_front,
                    r_in: d / 2.0,
                    r_seat: rs,
                    strip_len: 2.0 * std::f64::consts::PI * (rs - h.thick / 2.0),
                    to_glass: glass_back - seat_front,
                    passage_r,
                    passage_z: pz,
                    frame: f,
                });
            }
            (r_seat + p.pod_wall, format!("window port, {} mm clear", fmt_num(d)))
        }
        ExtraKind::Opening(d) => {
            cuts.push(Node::cyl(f, z_back - 1.0, z_face + 1.0, d / 2.0).note(&format!("{}: opening to the air", x.name)));
            cuts.push(Node::cyl(f, z_back - 1.0, z_back + 3.0, d / 2.0 + 4.0).note(&format!("{}: counterbore for the sensor holder and its O-ring", x.name)));
            (d / 2.0 + 4.0 + p.pod_wall, format!("opening, {} mm", fmt_num(d)))
        }
        ExtraKind::Camera => (0.0, String::new()),
    };
    Feature {
        name: x.name.clone(),
        what,
        frame: f,
        turn_deg: x.turn_deg,
        tilt_deg: x.tilt_deg,
        solids: vec![Node::cyl(f, z_back, z_face, r_pod).note(&format!("{}: port boss", x.name))],
        cuts,
        visor: None,
        parts,
        keep_out,
        obstacles: Vec::new(),
        board_env: None,
        cam: None,
        stack: None,
        small,
        visor_cuts: Vec::new(),
        fibre: None,
        heater,
        grating: None,
        optics: None,
        lens: None,
        tip_obstacle: None,
    }
}

// ---------------------------------------------------------------------------
// Checks

/// Points on the side wall of a cylinder, about `step` apart.
pub fn cyl_side_points(f: &Frame, z0: f64, z1: f64, r: f64, step: f64) -> Vec<V3> {
    let mut v = Vec::new();
    if z1 <= z0 {
        return v;
    }
    let nz = ((z1 - z0) / step).ceil().max(1.0) as usize;
    let na = ((2.0 * std::f64::consts::PI * r / step).ceil() as usize).max(8);
    for k in 0..=nz {
        let z = z0 + (z1 - z0) * k as f64 / nz as f64;
        for a in 0..na {
            let t = 2.0 * std::f64::consts::PI * a as f64 / na as f64;
            v.push(f.to_world(V3::new(r * t.cos(), r * t.sin(), z)));
        }
    }
    v
}

/// Result of the small-bore wall check for one group of bores.
#[derive(Clone, Debug)]
pub struct SmallWall {
    pub group: String,
    pub min: f64,
    pub against: String,
}

/// Thinnest material round each small bore (fibre channel, heater seat, wire
/// passage, bolt hole): to the bores of other cameras and ports, to the bores
/// of its own camera it must avoid, to other groups' small bores, and (where
/// asked) to the outside of the nose. `cross_only` limits it to other
/// features, which is what camera spacing can change.
/// True when every point of a sphere of radius `r` round `c` is inside the solid.
fn probe_inside(body: &Node, c: V3, r: f64) -> bool {
    let mut dirs = Vec::new();
    for i in -1i32..=1 {
        for j in -1i32..=1 {
            for k in -1i32..=1 {
                if i != 0 || j != 0 || k != 0 {
                    dirs.push(V3::new(i as f64, j as f64, k as f64).unit());
                }
            }
        }
    }
    dirs.iter().all(|d| body.contains(c + *d * r) && body.contains(c + *d * (r * 0.5)))
}

#[allow(clippy::too_many_arguments)]
fn small_walls(feats: &[Feature], extra: &[SmallCut], body: &Node, step: f64, plate_back: f64, cross_only: bool, wall: f64) -> Vec<SmallWall> {
    let mut all: Vec<(usize, &SmallCut)> = Vec::new();
    for (i, f) in feats.iter().enumerate() {
        for s in &f.small {
            all.push((i, s));
        }
    }
    for s in extra {
        all.push((usize::MAX, s));
    }
    let cut_bbs: Vec<Aabb> = feats.iter().map(|f| f.cuts.iter().fold(Aabb::empty(), |a, n| a.merge(&n.bb))).collect();
    let mut out: Vec<SmallWall> = Vec::new();
    for &(owner, sc) in &all {
        let (fr, z0, z1, r) = sc.side;
        let mut best = (f64::INFINITY, String::new());
        for pt in cyl_side_points(&fr, z0, z1, r, step) {
            if !body.contains(pt) {
                continue;
            }
            for (j, g) in feats.iter().enumerate() {
                if j == owner || aabb_dist(&cut_bbs[j], pt) >= best.0 {
                    continue;
                }
                for c in &g.cuts {
                    if aabb_dist(&c.bb, pt) >= best.0 {
                        continue;
                    }
                    let d = c.sdf(pt);
                    if d < best.0 {
                        best = (d, format!("{} ({})", g.name, c.comment.clone().unwrap_or_else(|| "bore".into())));
                    }
                }
            }
            for &(o2, s2) in &all {
                if s2.group == sc.group || (cross_only && o2 == owner) {
                    continue;
                }
                if aabb_dist(&s2.node.bb, pt) >= best.0 {
                    continue;
                }
                let d = s2.node.sdf(pt);
                if d < best.0 {
                    best = (d, format!("{} {}", s2.group, s2.what));
                }
            }
            if cross_only {
                continue;
            }
            for c in &sc.avoid_own {
                if aabb_dist(&c.bb, pt) >= best.0 {
                    continue;
                }
                let d = c.sdf(pt);
                if d < best.0 {
                    best = (d, format!("its own {}", c.comment.clone().unwrap_or_else(|| "bore".into())));
                }
            }
            if sc.check_outside && pt.y > plate_back + 3.0 {
                let mut d = -body.sdf(pt);
                // The distance bound is pessimistic where solids overlap
                // (end faces of the pod and the shroud): confirm by probing a
                // sphere of points at the required wall.
                if d < wall {
                    let mut r = d.max(0.0);
                    while r < 3.0 * wall && probe_inside(body, pt, r + 0.25) {
                        r += 0.25;
                    }
                    d = d.max(r);
                }
                if d < best.0 {
                    best = (d, "the outside of the nose".into());
                }
            }
        }
        match out.iter_mut().find(|w| w.group == sc.group) {
            Some(w) => {
                if best.0 < w.min {
                    w.min = best.0;
                    w.against = format!("{} to {}", sc.what, best.1);
                }
            }
            None => out.push(SmallWall { group: sc.group.clone(), min: best.0, against: format!("{} to {}", sc.what, best.1) }),
        }
    }
    out
}

fn aabb_dist(bb: &Aabb, p: V3) -> f64 {
    let dx = (bb.lo.x - p.x).max(0.0).max(p.x - bb.hi.x);
    let dy = (bb.lo.y - p.y).max(0.0).max(p.y - bb.hi.y);
    let dz = (bb.lo.z - p.z).max(0.0).max(p.z - bb.hi.z);
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// Thinnest material between the bores of two different features, found by
/// sampling the surfaces of each feature's bores (inside the body) and
/// measuring the distance to every other feature's bores. Stops early once
/// anything thinner than `stop_below` is found.
fn feature_walls(feats: &[Feature], body: &Node, step: f64, stop_below: f64) -> (f64, String) {
    feature_walls_with(feats, body, step, stop_below, None)
}

/// As `feature_walls`; with `only = Some(k)`, just the walls round feature k.
fn feature_walls_with(feats: &[Feature], body: &Node, step: f64, stop_below: f64, only: Option<usize>) -> (f64, String) {
    let cut_bbs: Vec<Aabb> = feats.iter().map(|f| f.cuts.iter().fold(Aabb::empty(), |a, n| a.merge(&n.bb))).collect();
    let mut best = (f64::INFINITY, String::new());
    for (i, a) in feats.iter().enumerate() {
        if let Some(k) = only {
            // Other features' points matter only near feature k.
            if i != k && aabb_gap(&cut_bbs[i], &cut_bbs[k]) > p_wall_reach(stop_below) {
                continue;
            }
        }
        let mut pts = Vec::new();
        a.cuts.iter().for_each(|c| c.surface_points(step, &mut pts));
        for pt in pts {
            if !body.contains(pt) {
                continue;
            }
            for (j, bf) in feats.iter().enumerate() {
                if i == j || aabb_dist(&cut_bbs[j], pt) >= best.0 {
                    continue;
                }
                if let Some(k) = only {
                    if i != k && j != k {
                        continue;
                    }
                }
                for c in &bf.cuts {
                    if aabb_dist(&c.bb, pt) >= best.0 {
                        continue;
                    }
                    let d = c.sdf(pt);
                    if d < best.0 {
                        best = (d, format!("{} and {}", a.name, bf.name));
                        if best.0 < stop_below {
                            return best;
                        }
                    }
                }
            }
        }
    }
    best
}

fn aabb_gap(a: &Aabb, b: &Aabb) -> f64 {
    let dx = (a.lo.x - b.hi.x).max(b.lo.x - a.hi.x).max(0.0);
    let dy = (a.lo.y - b.hi.y).max(b.lo.y - a.hi.y).max(0.0);
    let dz = (a.lo.z - b.hi.z).max(b.lo.z - a.hi.z).max(0.0);
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn p_wall_reach(stop_below: f64) -> f64 {
    if stop_below.is_finite() {
        stop_below.max(0.0) + 1.0
    } else {
        f64::INFINITY
    }
}

/// Smallest gap between the board envelopes (board plus cable room).
fn board_gaps(feats: &[Feature], step: f64) -> (f64, String) {
    let mut best = (f64::INFINITY, String::new());
    for (i, a) in feats.iter().enumerate() {
        let Some(ea) = &a.board_env else { continue };
        let mut pts = Vec::new();
        ea.surface_points(step, &mut pts);
        for (j, b) in feats.iter().enumerate() {
            if i == j {
                continue;
            }
            let Some(eb) = &b.board_env else { continue };
            for &pt in &pts {
                let d = eb.sdf(pt);
                if d < best.0 {
                    best = (d, format!("{} and {}", a.name, b.name));
                }
            }
        }
    }
    best
}

/// Points of parts that must stay clear of the nose but are inside it.
fn keep_out_hits(feats: &[Feature], solid: &Node, step: f64) -> Vec<String> {
    let mut v = Vec::new();
    for f in feats {
        for (k, part) in f.keep_out.iter().enumerate() {
            let mut pts = Vec::new();
            part.surface_points(step, &mut pts);
            let n = pts.iter().filter(|&&p| part.contains(p) && solid.contains(p)).count();
            if n > 0 {
                v.push(format!("{}: part {} touches the nose at {} sampled points", f.name, k + 1, n));
            }
        }
    }
    v
}

/// Rays of one camera's full view (plus 90% of the margins) from every part
/// of the lens front, marched out past everything. Returns (rays, blocked,
/// first blocking point).
pub fn ray_check(f: &Feature, solid: &Node, obstacles: &[&Node], p: &NoseParams) -> (usize, usize, Option<V3>) {
    let Some(c) = &f.cam else { return (0, 0, None) };
    let m = 0.9 * p.field_margin_deg * DEG;
    let th = (c.tan_h.atan() + m).tan();
    let tv = (c.tan_v.atan() + m).tan();
    let r0 = c.front_r + 0.9 * p.clear_margin;
    let mut bb = solid.bb;
    for o in obstacles {
        bb = bb.merge(&o.bb);
    }
    let mut dirs = Vec::new();
    let k = 10;
    for i in 0..=k {
        let s = -1.0 + 2.0 * i as f64 / k as f64;
        for (u, v) in [(s, -1.0), (s, 1.0), (-1.0, s), (1.0, s)] {
            dirs.push(V3::new(u * th, v * tv, 1.0).unit());
        }
    }
    let (sz, sr) = match c.pupil {
        Some((zp, rp)) => (zp, rp + 0.9 * p.clear_margin),
        None => (c.front_z + 0.01, r0),
    };
    let mut starts = vec![V3::new(0.0, 0.0, sz)];
    for a in 0..24 {
        let t = a as f64 / 24.0 * 2.0 * std::f64::consts::PI;
        starts.push(V3::new(sr * t.cos(), sr * t.sin(), sz));
    }
    let (mut total, mut blocked, mut first) = (0, 0, None);
    for s in &starts {
        for d in &dirs {
            // Start where the ray leaves the lens front; with a known pupil,
            // rays that would miss the lens front do not exist.
            let t0 = ((c.front_z + 0.01 - s.z) / d.z).max(0.0);
            let q0 = *s + *d * t0;
            if q0.x.hypot(q0.y) > r0 + 1e-9 {
                continue;
            }
            let p0 = f.frame.to_world(q0);
            let dw = f.frame.ex * d.x + f.frame.ey * d.y + f.frame.ez * d.z;
            // Leave the box round everything.
            let mut t_exit = f64::INFINITY;
            for (o, dd, lo, hi) in [(p0.x, dw.x, bb.lo.x, bb.hi.x), (p0.y, dw.y, bb.lo.y, bb.hi.y), (p0.z, dw.z, bb.lo.z, bb.hi.z)] {
                if dd.abs() > 1e-12 {
                    let t = if dd > 0.0 { (hi - o) / dd } else { (lo - o) / dd };
                    t_exit = t_exit.min(t.max(0.0));
                }
            }
            total += 1;
            let mut t = 0.0;
            while t <= t_exit + 0.5 {
                let q = p0 + dw * t;
                if solid.contains(q) || obstacles.iter().any(|o| o.contains(q)) {
                    blocked += 1;
                    if first.is_none() {
                        first = Some(q);
                    }
                    break;
                }
                t += 0.2;
            }
        }
    }
    (total, blocked, first)
}

// ---------------------------------------------------------------------------
// The whole nose

#[derive(Clone, Debug)]
pub struct Check {
    pub name: String,
    pub ok: bool,
    pub detail: String,
}

#[derive(Clone, Debug)]
pub struct NosePlan {
    pub params: NoseParams,
    pub features: Vec<Feature>,
    /// Centre-line spacing at the datum faces: across, up-down.
    pub pitch: (f64, f64),
    /// Plate extent: x from, x to, z from, z to.
    pub plate: [f64; 4],
    pub solid: Node,
    pub checks: Vec<Check>,
    pub notes: Vec<String>,
    pub volume_mm3: f64,
    /// Everything behind the plate's back face (boards, cable room, shrouds).
    pub behind: Aabb,
    /// How far the nose reaches in front of the plate's front face.
    pub front_depth: f64,
    pub min_wall: (f64, String),
    pub min_board_gap: (f64, String),
    /// Revision 3 results (empty or None when those parts are off).
    pub lid: Option<lid::LidPlan>,
    pub small_walls: Vec<SmallWall>,
    pub fibres: Vec<FibreReport>,
    pub grating: Option<GratingReport>,
    /// Revision 4: the timing-light tip pieces, and the comparison of the
    /// three candidate places for the light, worked out on the first camera.
    pub tips: Vec<crate::tip::TipReport>,
    pub tip_study: Option<Vec<crate::tip::Candidate>>,
}

impl NosePlan {
    pub fn all_ok(&self) -> bool {
        self.checks.iter().all(|c| c.ok)
    }
    pub fn mass_g(&self, density_g_cm3: f64) -> f64 {
        self.volume_mm3 / 1000.0 * density_g_cm3
    }
    pub fn cameras(&self) -> impl Iterator<Item = &Feature> {
        self.features.iter().filter(|f| f.cam.is_some())
    }
}

pub const ALUMINIUM_G_CM3: f64 = 2.70;
pub const PETG_G_CM3: f64 = 1.27;

fn positions(layout: &Layout, pitch: (f64, f64)) -> Vec<(f64, f64)> {
    match &layout.arrangement {
        Arrangement::Grid { rows, cols } => layout
            .cameras
            .iter()
            .map(|c| {
                let (r, col) = c.grid_pos.unwrap_or((0, 0));
                ((col as f64 - (*cols as f64 - 1.0) / 2.0) * pitch.0, ((*rows as f64 - 1.0) / 2.0 - r as f64) * pitch.1)
            })
            .collect(),
        Arrangement::Offsets(offs) => {
            let mut min_sep = f64::INFINITY;
            for i in 0..offs.len() {
                for j in i + 1..offs.len() {
                    let s = (offs[i].0 - offs[j].0).hypot(offs[i].1 - offs[j].1);
                    if s > 1e-6 {
                        min_sep = min_sep.min(s);
                    }
                }
            }
            let k = if min_sep.is_finite() { pitch.0 / min_sep } else { 0.0 };
            offs.iter().map(|&(dx, dy)| (dx * k, dy * k)).collect()
        }
    }
}

fn main_features(layout: &Layout, p: &NoseParams, pitch: (f64, f64)) -> Result<Vec<Feature>> {
    let pos = positions(layout, pitch);
    layout
        .cameras
        .iter()
        .zip(pos)
        .map(|(c, at)| camera_feature(&c.name, "main camera", c.yaw_deg, c.pitch_deg, at, &c.optics, p, p.grating.as_ref().filter(|g| g.camera == c.name), 0))
        .collect()
}

fn slab_body(feats: &[Feature], p: &NoseParams) -> Node {
    let mut v = vec![Node::cuboid(Frame::world(), V3::new(-5000.0, -p.plate_t, -5000.0), V3::new(5000.0, 0.0, 5000.0))];
    for f in feats {
        v.extend(f.solids.iter().cloned());
    }
    Node::union(v)
}

fn quick_ok(feats: &[Feature], p: &NoseParams) -> bool {
    quick_ok_with(feats, p, None)
}

fn quick_ok_with(feats: &[Feature], p: &NoseParams, only: Option<usize>) -> bool {
    let body = slab_body(feats, p);
    let (w, _) = feature_walls_with(feats, &body, 1.5, p.wall_min, only);
    if w < p.wall_min {
        return false;
    }
    if feats.iter().any(|f| !f.small.is_empty()) {
        let sw = small_walls(feats, &[], &body, 1.5, -p.plate_t, true, p.small_wall);
        if sw.iter().any(|s| s.min < p.small_wall) {
            return false;
        }
    }
    board_gaps(feats, 2.0).0 >= p.board_gap
}

fn assemble(feats: &[Feature], p: &NoseParams) -> (Node, [f64; 4]) {
    assemble_with(feats, p, None)
}

/// The plate rectangle needed by the pods (everything that passes through the
/// plate's thickness, plus the border): x from, x to, z from, z to.
fn base_plate(feats: &[Feature], p: &NoseParams) -> [f64; 4] {
    let mut bb = Aabb::empty();
    for f in feats {
        let mut pts = Vec::new();
        f.solids.iter().for_each(|s| s.surface_points(2.0, &mut pts));
        for q in pts {
            if q.y >= -p.plate_t - 0.01 && q.y <= 0.01 {
                bb.add(q);
            }
        }
        bb.add(f.frame.o);
    }
    [bb.lo.x - p.border, bb.hi.x + p.border, bb.lo.z - p.border, bb.hi.z + p.border]
}

/// Assemble the nose. With `lid`, the plate is the lid design's rounded
/// outline and the bolt holes are cut through it.
fn assemble_with(feats: &[Feature], p: &NoseParams, lid: Option<&lid::LidPlan>) -> (Node, [f64; 4]) {
    let (plate_node, plate) = match lid {
        Some(lp) => (lid::plate_node(&lp.plate, p.plate_t), [lp.plate.x0, lp.plate.x1, lp.plate.z0, lp.plate.z1]),
        None => {
            let plate = base_plate(feats, p);
            (Node::cuboid(Frame::world(), V3::new(plate[0], -p.plate_t, plate[2]), V3::new(plate[1], 0.0, plate[3])), plate)
        }
    };
    let mut body = vec![plate_node.note("plate (front face Y = 0)")];
    let mut cuts = Vec::new();
    let mut visors = Vec::new();
    for f in feats {
        body.extend(f.solids.iter().cloned());
        cuts.extend(f.cuts.iter().cloned());
        cuts.extend(f.small.iter().map(|s| s.node.clone()));
        if let Some(v) = &f.visor {
            if f.visor_cuts.is_empty() {
                visors.push(v.clone());
            } else {
                visors.push(Node::diff(v.clone(), f.visor_cuts.clone()));
            }
        }
    }
    if let Some(lp) = lid {
        cuts.extend(lp.bolts.iter().map(|b| b.cut.node.clone()));
    }
    let core = Node::diff(Node::union(body), cuts);
    let mut all = vec![core];
    all.extend(visors);
    (Node::union(all), plate)
}

/// Candidate positions for an extra port: the centre first, then outwards
/// along the vertical and horizontal centre lines.
/// With a placement hint, only in that direction.
fn candidates(hint: Option<Side>) -> Vec<(f64, f64)> {
    let mut v = vec![(0.0, 0.0)];
    for k in 1..=200 {
        let d = k as f64 * 2.0;
        match hint {
            None => v.extend([(0.0, -d), (0.0, d), (-d, 0.0), (d, 0.0)]),
            Some(Side::Below) => v.push((0.0, -d)),
            Some(Side::Above) => v.push((0.0, d)),
            Some(Side::Left) => v.push((-d, 0.0)),
            Some(Side::Right) => v.push((d, 0.0)),
        }
    }
    v
}

fn rays_ok(feats: &[Feature], solid: &Node, p: &NoseParams) -> Vec<(String, usize, usize, Option<V3>)> {
    feats
        .iter()
        .filter(|f| f.cam.is_some())
        .map(|f| {
            // Window frames of every camera, and the timing-light tip pieces
            // of the other cameras (each tip is in its own camera's view by design).
            let mut obstacles: Vec<&Node> = feats.iter().flat_map(|g| g.obstacles.iter()).collect();
            obstacles.extend(feats.iter().filter(|g| g.name != f.name).filter_map(|g| g.tip_obstacle.as_ref()));
            let (t, b, first) = ray_check(f, solid, &obstacles, p);
            (f.name.clone(), t, b, first)
        })
        .collect()
}

pub fn plan(layout: &Layout, p: &NoseParams, volume_step: f64) -> Result<NosePlan> {
    p.validate()?;
    if !(volume_step.is_finite() && (0.2..=5.0).contains(&volume_step)) {
        return Err("volume step must be between 0.2 and 5 mm".into());
    }
    let mut notes = Vec::new();
    for c in &layout.cameras {
        let theta = c.axis().y.clamp(-1.0, 1.0).acos() / DEG;
        if theta > 50.0 {
            return Err(format!(
                "{} points {:.0} degrees away from the unit's centre line; this nose (pods on a flat plate) is made for up to 50. A different nose shape is needed",
                c.name, theta
            ));
        }
        if p.lens.focal_mm > 0.0 && (c.optics.lens.focal_mm - p.lens.focal_mm).abs() > 0.3 {
            notes.push(format!(
                "WARNING: {} has a {} mm lens in the lens set, but the lens body is the {}. The view is worked out for {} mm; the mechanical sizes are the {}'s.",
                c.name,
                fmt_num(c.optics.lens.focal_mm),
                p.lens.name,
                fmt_num(c.optics.lens.focal_mm),
                p.lens.name
            ));
        }
    }
    let names: Vec<&str> = layout.cameras.iter().map(|c| c.name.as_str()).collect();
    for x in &p.extras {
        if names.contains(&x.name.as_str()) {
            return Err(format!("extra port name {} is already a main camera", x.name));
        }
    }

    // Smallest spacing that keeps the walls and the boards apart; then widen
    // if any camera's view is blocked.
    let (rows, cols) = match &layout.arrangement {
        Arrangement::Grid { rows, cols } => (*rows, *cols),
        Arrangement::Offsets(_) => (0, 0),
    };
    let far = 5000.0;
    let mut pitch = (10.0, 10.0);
    let search = |fixed: (f64, f64), which: usize| -> Result<f64> {
        // Coarse steps first, then back one coarse step and go up by 1 mm.
        let mut v = 10.0;
        let mut stepv = 8.0;
        loop {
            let pt = if which == 0 { (v, fixed.1) } else { (fixed.0, v) };
            let feats = main_features(layout, p, pt)?;
            if quick_ok(&feats, p) {
                if stepv > 1.0 && v > 10.0 {
                    v -= stepv;
                    stepv = 1.0;
                } else {
                    return Ok(v);
                }
            }
            v += stepv;
            if v > 1000.0 {
                return Err("could not find a spacing that keeps the cameras apart; check the parameters".into());
            }
        }
    };
    if layout.cameras.len() > 1 {
        if rows == 0 {
            pitch.0 = search((10.0, 10.0), 0)?;
            pitch.1 = pitch.0;
        } else {
            if cols > 1 {
                pitch.0 = search((10.0, far), 0)?;
            }
            if rows > 1 {
                pitch.1 = search((pitch.0, 10.0), 1)?;
            }
            // The diagonal neighbours may need a little more.
            while !quick_ok(&main_features(layout, p, pitch)?, p) {
                pitch = (pitch.0 + 1.0, pitch.1 + 1.0);
                if pitch.0 > 1000.0 {
                    return Err("could not find a spacing that keeps the cameras apart".into());
                }
            }
        }
    }
    let mut feats = main_features(layout, p, pitch)?;
    for _ in 0..60 {
        let (solid, _) = assemble(&feats, p);
        if rays_ok(&feats, &solid, p).iter().all(|r| r.2 == 0) {
            break;
        }
        pitch = (pitch.0 + 2.0, pitch.1 + 2.0);
        feats = main_features(layout, p, pitch)?;
    }

    // Extra ports, each at the first candidate spot where it clears everything.
    let centre_optics = layout.cameras.first().map(|c| c.optics.clone()).ok_or("the lens set has no cameras")?;
    // The spectral camera's own lens, when it has one.
    let (c5_body, c5_depth, c5_optics) = match &p.c5_lens {
        Some(lb) => (
            lb.clone(),
            p.c5_pupil_depth,
            Optics { sensor: centre_optics.sensor.clone(), lens: crate::optics::Lens { focal_mm: lb.focal_mm, f_number: lb.f_number } },
        ),
        None => (p.lens.clone(), p.pupil_depth, centre_optics.clone()),
    };
    for x in &p.extras {
        let mut placed = false;
        let choices: &[u8] = if x.kind == ExtraKind::Camera && p.fibre.is_some() { &[0, 1, 2] } else { &[0] };
        for (at, choice) in candidates(x.side).into_iter().flat_map(|a| choices.iter().map(move |&c| (a, c))) {
            let feat = match x.kind {
                ExtraKind::Camera => camera_feature_with(
                    &x.name,
                    match (p.grating.as_ref().map_or(false, |g| g.camera == x.name), p.c5_lens.is_some()) {
                        (true, false) => "spectral camera (same board and lens; grating in front of the lens)",
                        (true, true) => "spectral camera (same board, its own small lens; grating in front of the lens)",
                        (false, false) => "spectral camera (same board, lens and window)",
                        (false, true) => "spectral camera (same board, its own small lens)",
                    },
                    x.turn_deg,
                    x.tilt_deg,
                    at,
                    &c5_optics,
                    p,
                    p.grating.as_ref().filter(|g| g.camera == x.name),
                    choice,
                    &c5_body,
                    c5_depth,
                )?,
                _ => port_feature(x, at, p),
            };
            let mut trial = feats.clone();
            trial.push(feat);
            if !quick_ok_with(&trial, p, Some(trial.len() - 1)) {
                continue;
            }
            let (solid, _) = assemble(&trial, p);
            if !keep_out_hits(&trial, &solid, 2.0).is_empty() {
                continue;
            }
            if rays_ok(&trial, &solid, p).iter().any(|r| r.2 > 0) {
                continue;
            }
            feats = trial;
            placed = true;
            break;
        }
        if !placed {
            return Err(format!("could not find a place for the extra port {} that clears the cameras", x.name));
        }
    }

    // Revision 3: the lid pattern (plate outline and bolts).
    let lid_plan = match &p.lid {
        Some(ls) => {
            let (solid0, _) = assemble(&feats, p);
            Some(lid::design(&feats, p, ls, &solid0)?)
        }
        None => None,
    };

    // Final solid and checks.
    let (solid, plate) = assemble_with(&feats, p, lid_plan.as_ref());
    let mut checks = Vec::new();
    let body = {
        let mut v = vec![Node::cuboid(Frame::world(), V3::new(plate[0], -p.plate_t, plate[2]), V3::new(plate[1], 0.0, plate[3]))];
        feats.iter().for_each(|f| v.extend(f.solids.iter().cloned()));
        Node::union(v)
    };
    let min_wall = feature_walls(&feats, &body, 0.75, f64::NEG_INFINITY);
    checks.push(Check {
        name: "Wall between different cameras and ports".into(),
        ok: min_wall.0 >= p.wall_min - 0.3,
        detail: format!(
            "thinnest {:.1} mm (between {}), required {} mm; sampled every 0.75 mm, so good to about 0.3 mm",
            min_wall.0,
            min_wall.1,
            fmt_num(p.wall_min)
        ),
    });
    for r in rays_ok(&feats, &solid, p) {
        checks.push(Check {
            name: format!("{}: full view clear", r.0),
            ok: r.2 == 0,
            detail: if r.2 == 0 {
                format!(
                    "{} rays (corners and edges of the view plus {} deg, from every part of the lens front plus {} mm) all leave without touching the nose, its window frame, the visors or a neighbour",
                    r.1,
                    fmt_num(0.9 * p.field_margin_deg),
                    fmt_num(0.9 * p.clear_margin)
                )
            } else {
                let q = r.3.unwrap_or(V3::new(0.0, 0.0, 0.0));
                format!("{} of {} rays are blocked, the first at ({:.1}, {:.1}, {:.1})", r.2, r.1, q.x, q.y, q.z)
            },
        });
    }
    let hits = keep_out_hits(&feats, &solid, 1.0);
    checks.push(Check {
        name: "Lenses, lock screws, boards, cable room and windows clear of the nose".into(),
        ok: hits.is_empty(),
        detail: if hits.is_empty() { "no sampled point of any of them is inside the nose".into() } else { hits.join("; ") },
    });
    let min_board_gap = board_gaps(&feats, 1.0);
    if min_board_gap.0.is_finite() {
        checks.push(Check {
            name: "Boards (with their cable room) clear of each other behind the plate".into(),
            ok: min_board_gap.0 >= p.board_gap - 0.3,
            detail: format!("smallest gap {:.1} mm (between {}), required {} mm", min_board_gap.0, min_board_gap.1, fmt_num(p.board_gap)),
        });
    }
    for f in feats.iter() {
        if let Some(s) = &f.stack {
            let lb = f.lens.as_ref().unwrap_or(&p.lens);
            let ok = (s.z_pad - p.shim + p.board.sensor_above_pcb + lb.flange).abs() < 1e-9;
            let rear_gap = (-lb.rear) - (s.z_pcb_front + p.board.front_part_h);
            checks.push(Check {
                name: format!("{}: sensor at the flange distance", f.name),
                ok: ok && rear_gap > 0.5 && s.z_sensor < -lb.rear - 0.5,
                detail: format!(
                    "datum face to sensor {} mm with {} mm of shims under the board; lens rear is {:.1} mm clear of the parts beside the sensor{}",
                    fmt_num(lb.flange),
                    fmt_num(p.shim),
                    rear_gap,
                    if lb.focus_by_thread { " (this lens has no flange: it is focused by turning it in its M12 thread and locking it with a nut; the board sits where the other boards sit)" } else { "" }
                ),
            });
            let open_ok = match p.window.kind {
                WindowKind::Glass => true,
                WindowKind::Filter => s.clear_d >= s.needed_d - 0.2 * p.clear_margin,
            };
            checks.push(Check {
                name: format!("{}: window opening", f.name),
                ok: open_ok && s.ring_wall >= 0.8,
                detail: format!(
                    "the view (plus margins) needs {:.1} mm at the {}; the {} is {:.1} mm{}{}",
                    s.needed_d,
                    if p.window.kind == WindowKind::Glass { "window's outer face" } else { "front of the filter" },
                    if p.window.kind == WindowKind::Glass { "opening in the ledge under the glass" } else { "filter's clear aperture" },
                    s.clear_d,
                    if s.ledge_w.is_finite() { format!(", ledge {:.1} mm", s.ledge_w) } else { String::new() },
                    if s.ring_wall.is_finite() { format!(", retaining ring {:.1} mm thick at its thinnest", s.ring_wall) } else { String::new() }
                ),
            });
        }
    }

    let (small_walls, fibres, grating) = rev3_checks(&feats, p, &solid, lid_plan.as_ref(), &mut checks, &mut notes);
    let (tips, tip_study) = rev4_checks(&feats, p, &solid, &mut checks);

    // Mass, and the room needed behind the plate.
    let volume = csg::volume(&solid, volume_step);
    let mut behind = Aabb::empty();
    let mut front_depth: f64 = 0.0;
    for f in &feats {
        let mut pts = Vec::new();
        f.solids.iter().for_each(|s| s.surface_points(2.0, &mut pts));
        if let Some(e) = &f.board_env {
            e.surface_points(2.0, &mut pts);
        }
        if let Some(v) = &f.visor {
            v.surface_points(2.0, &mut pts);
        }
        for q in pts {
            if q.y < -p.plate_t {
                behind.add(q);
            }
            front_depth = front_depth.max(q.y);
        }
    }
    if behind.lo.x > behind.hi.x {
        behind = Aabb { lo: V3::new(0.0, -p.plate_t, 0.0), hi: V3::new(0.0, -p.plate_t, 0.0) };
    }
    Ok(NosePlan {
        params: p.clone(),
        features: feats,
        pitch,
        plate,
        solid,
        checks,
        notes,
        volume_mm3: volume,
        behind,
        front_depth,
        min_wall,
        min_board_gap,
        lid: lid_plan,
        small_walls,
        fibres,
        grating,
        tips,
        tip_study,
    })
}

/// Revision 4 checks: each tip piece's glow, what it blocks, and the paper
/// comparison of the three candidate places for the light.
fn rev4_checks(feats: &[Feature], p: &NoseParams, solid: &Node, checks: &mut Vec<Check>) -> (Vec<crate::tip::TipReport>, Option<Vec<crate::tip::Candidate>>) {
    let Some(ts) = &p.tip else { return (Vec::new(), None) };
    let mut tips = Vec::new();
    for f in feats {
        let Some(r) = crate::tip::tip_report(f, feats, solid, ts) else { continue };
        let o = f.optics.as_ref().map(|o| (o.sensor.width_px as f64, o.sensor.height_px as f64)).unwrap_or((1.0, 1.0));
        let g = &r.design;
        let in_top = g.mask.map(|m| m[3] <= 0.3 * o.1).unwrap_or(false);
        let copy = r.copy_frac.unwrap_or(0.0);
        checks.push(Check {
            name: format!("{}: timing-light tip piece costs little sky", f.name),
            ok: g.in_picture() && g.mask_frac + copy <= ts.max_mask_frac + 1e-12 && in_top,
            detail: match g.mask {
                Some(m) => format!(
                    "glow {:.0} px across, centred at column {:.0}, row {:.0} (pupil {} mm behind the lens front{}); the rectangle to mask (the glow plus everything the tip piece dims) is columns {:.0}-{:.0}, rows {:.0}-{:.0}: {:.1}% of the picture (allowed {}%), all in the top {:.0}% of it",
                    g.diam,
                    g.col,
                    g.row,
                    fmt_num(r.design_depth),
                    if r.depth_assumed { ", ASSUMED" } else { "" },
                    m[0],
                    m[1],
                    m[2],
                    m[3],
                    100.0 * g.mask_frac,
                    fmt_num(100.0 * ts.max_mask_frac),
                    100.0 * m[3] / o.1
                ) + &match (r.first_order_px, r.copy_frac) {
                    (Some(px), Some(cf)) => format!(
                        ". Through the grating the light also makes a first-order copy of the glow about {:.0} px to the side (green light, 525 nm, ASSUMED); masking it too costs {:.1}% more, {:.1}% in all",
                        px,
                        100.0 * cf,
                        100.0 * (g.mask_frac + cf)
                    ),
                    _ => String::new(),
                },
                None => "the glow does not reach the picture".into(),
            },
        });
        checks.push(Check {
            name: format!("{}: timing-light glow wide enough for the analyser's strip", f.name),
            ok: g.strip_w >= 100.0,
            detail: format!(
                "the glow is {:.0} px wide across rows 0 to 8 (the strip the timing analyser measures). At least 100 px is asked here; timelight's example is 400 x 8, and its precision falls with the square root of the strip's area ({:.0} px: about {:.1} times the noise of 400 px)",
                g.strip_w,
                g.strip_w,
                (400.0 / g.strip_w.max(1.0)).sqrt()
            ),
        });
        tips.push(r);
    }
    let study = feats.iter().find(|f| f.fibre.as_ref().map_or(false, |g| g.tip.is_some())).and_then(|f| crate::tip::study(f, feats, solid, p, ts, &[40.0, 80.0]));
    (tips, study)
}

// ---------------------------------------------------------------------------
// Revision 3 checks and predictions

/// Where one timing-light fibre ends, and what its camera would see of it.
#[derive(Clone, Debug)]
pub struct FibreReport {
    pub name: String,
    pub start: V3,
    pub end: V3,
    pub length: f64,
    /// Entrance pupil depth behind the lens front used for the prediction.
    pub depth: f64,
    pub depth_assumed: bool,
    /// Predicted position of the fibre end in the picture (column from the
    /// left, row from the top, pixels), and its distance from the pupil.
    pub col: f64,
    pub row: f64,
    pub s: f64,
    pub blob_px: Option<f64>,
    pub in_view: bool,
    pub in_top_band: bool,
    pub blob_reaches: bool,
    /// The point the channel was aimed at in the picture.
    pub aim_col: f64,
    pub aim_row: f64,
    /// How far in from the visor's inner face the fibre end would have to
    /// sit (at the lip) to be at the aim point.
    pub reach_needed: f64,
    pub shortest_visor: Option<f64>,
    pub shortest_visor_blob: Option<f64>,
    pub seen_by: Vec<String>,
    /// (pupil depth, column, row) for other depths, to show the sensitivity.
    pub sensitivity: Vec<(f64, f64, f64)>,
}

#[derive(Clone, Debug)]
pub struct GratingReport {
    pub camera: String,
    pub geom: GratingGeom,
    pub assumption: String,
    /// Largest distance of any ray of the view from the axis at the grating's front face, and at the carrier lip and the lock ring.
    pub need_r: f64,
    pub need_r_lip: f64,
    pub need_r_lock: f64,
    pub need_square_any: f64,
    pub need_square_fixed: f64,
    pub need_round: f64,
    /// The same with the assumed pupil depth, when the real one is not given.
    pub with_assumed: Option<(f64, f64, f64)>,
    pub ok: bool,
    pub first_order_deg: f64,
    pub first_order_px: f64,
}

/// Picture position (column, row from the top-left, pixels) of a point given
/// in a camera's own frame, seen from the entrance pupil at z = `zp`; also
/// the distance s along the axis and the out-of-focus blob diameter (pixels).
pub fn picture_pos(local: V3, zp: f64, o: &Optics) -> Option<(f64, f64, f64, Option<f64>)> {
    let d = local - V3::new(0.0, 0.0, zp);
    if d.z <= 0.1 {
        return None;
    }
    let f = o.lens.focal_mm;
    let pix = o.sensor.pixel_mm();
    let col = o.sensor.width_px as f64 / 2.0 + f * (-d.x / d.z) / pix;
    let row = o.sensor.height_px as f64 / 2.0 - f * (d.y / d.z) / pix;
    let blob = o.lens.aperture_mm().map(|a| f * a / d.z / pix);
    Some((col, row, d.z, blob))
}

fn in_picture(col: f64, row: f64, o: &Optics) -> bool {
    (0.0..=o.sensor.width_px as f64).contains(&col) && (0.0..=o.sensor.height_px as f64).contains(&row)
}

fn blob_touches(col: f64, row: f64, blob: Option<f64>, o: &Optics) -> bool {
    let r = blob.unwrap_or(0.0) / 2.0;
    let (w, h) = (o.sensor.width_px as f64, o.sensor.height_px as f64);
    let dx = (0.0 - col).max(col - w).max(0.0);
    let dy = (0.0 - row).max(row - h).max(0.0);
    dx.hypot(dy) <= r
}

/// The light bundle of a camera's view at planes along its axis: for each
/// z, the largest distance of any ray from the axis, and the largest |x| and
/// |y|. Same rays as the view check.
fn bundle_at(f: &Feature, p: &NoseParams, pupil: Option<(f64, f64)>, zs: &[f64]) -> Vec<(f64, f64, f64)> {
    let mut out = vec![(0.0f64, 0.0f64, 0.0f64); zs.len()];
    let Some(c) = &f.cam else { return out };
    let m = 0.9 * p.field_margin_deg * DEG;
    let th = (c.tan_h.atan() + m).tan();
    let tv = (c.tan_v.atan() + m).tan();
    let r0 = c.front_r + 0.9 * p.clear_margin;
    let mut dirs = Vec::new();
    let k = 10;
    for i in 0..=k {
        let s = -1.0 + 2.0 * i as f64 / k as f64;
        for (u, v) in [(s, -1.0), (s, 1.0), (-1.0, s), (1.0, s)] {
            dirs.push(V3::new(u * th, v * tv, 1.0).unit());
        }
    }
    let (sz, sr) = match pupil {
        Some((zp, rp)) => (zp, rp + 0.9 * p.clear_margin),
        None => (c.front_z + 0.01, r0),
    };
    let mut starts = vec![V3::new(0.0, 0.0, sz)];
    for a in 0..48 {
        let t = a as f64 / 48.0 * 2.0 * std::f64::consts::PI;
        starts.push(V3::new(sr * t.cos(), sr * t.sin(), sz));
    }
    for s in &starts {
        for d in &dirs {
            let t0 = ((c.front_z + 0.01 - s.z) / d.z).max(0.0);
            let q0 = *s + *d * t0;
            if q0.x.hypot(q0.y) > r0 + 1e-9 {
                continue;
            }
            for (k, &z) in zs.iter().enumerate() {
                let q = *s + *d * ((z - s.z) / d.z);
                let o = &mut out[k];
                o.0 = o.0.max(q.x.hypot(q.y));
                o.1 = o.1.max(q.x.abs());
                o.2 = o.2.max(q.y.abs());
            }
        }
    }
    out
}

fn fibre_report(f: &Feature, feats: &[Feature], p: &NoseParams, solid: &Node) -> Option<FibreReport> {
    let fg = f.fibre.as_ref()?;
    let fb = p.fibre.as_ref()?;
    let o = f.optics.as_ref()?;
    let c = f.cam.as_ref()?;
    let (depth, assumed) = (c.depth, c.depth_assumed);
    let zp = c.front_z - depth;
    // With a tip piece, the light comes from its emitter, not the fibre end.
    let src_local = fg.tip.as_ref().map(|t| t.emitter_local).unwrap_or(fg.end_local);
    let src_world = fg.tip.as_ref().map(|t| t.emitter_world).unwrap_or(fg.end_world);
    let (col, row, s, blob) = picture_pos(src_local, zp, o)?;
    let h = o.sensor.height_px as f64;
    let in_view = in_picture(col, row, o);
    let in_top_band = row <= 0.1 * h && row >= 0.0;
    let blob_reaches = blob_touches(col, row, blob, o);
    let aim_col = o.sensor.width_px as f64 / 2.0 + o.lens.focal_mm * (-fg.aim.0) / o.sensor.pixel_mm();
    let aim_row = h / 2.0 - o.lens.focal_mm * fg.aim.1 / o.sensor.pixel_mm();
    let reach_needed = {
        let k = fg.z_lip - zp;
        let (tx, ty) = (fg.aim.0 * k, fg.aim.1 * k);
        (fg.end_local.x - tx).hypot(fg.end_local.y - ty)
    };
    // Shortest visor that puts the end in the picture (same pod, same flare).
    let br = fb.bore_d / 2.0;
    let z_face = fg.visor_z0 + 0.5;
    let (sp, cp) = fg.phi.sin_cos();
    let end_for = |len: f64| {
        let z_lip = z_face + len;
        let r_b = fg.visor_r0 + (z_lip - fg.visor_z0) * fg.visor_th - br - 0.3;
        V3::new(r_b * cp, r_b * sp, z_lip)
    };
    let mut shortest_visor = None;
    let mut shortest_visor_blob = None;
    for k in (0..=200).filter(|_| fg.tip.is_none()) {
        let len = k as f64;
        if let Some((cc, rr, _, bb)) = picture_pos(end_for(len), zp, o) {
            if shortest_visor.is_none() && in_picture(cc, rr, o) && rr <= 0.1 * h {
                shortest_visor = Some(len);
            }
            if shortest_visor_blob.is_none() && blob_touches(cc, rr, bb, o) {
                shortest_visor_blob = Some(len);
            }
        }
    }
    let seen_by = seen_by_others(src_world, &f.name, feats, solid);
    let mut sensitivity = Vec::new();
    for dd in [0.0, 5.0, 15.0, 25.0, 35.0] {
        if let Some((cc, rr, _, _)) = picture_pos(src_local, c.front_z - dd, o) {
            sensitivity.push((dd, cc, rr));
        }
    }
    Some(FibreReport {
        name: f.name.clone(),
        start: fg.start_world,
        end: fg.end_world,
        length: fg.length,
        depth,
        depth_assumed: assumed,
        col,
        row,
        s,
        blob_px: blob,
        in_view,
        in_top_band,
        blob_reaches,
        aim_col,
        aim_row,
        reach_needed,
        shortest_visor,
        shortest_visor_blob,
        seen_by,
        sensitivity,
    })
}

/// Which other cameras have a clear line from their entrance pupil (each at
/// its own pupil depth) to a point, with the point inside their view widened
/// by the blob size.
pub fn seen_by_others(pt: V3, own: &str, feats: &[Feature], solid: &Node) -> Vec<String> {
    let mut seen_by = Vec::new();
    for g in feats.iter().filter(|g| g.name != own) {
        let (Some(gc), Some(go)) = (&g.cam, &g.optics) else { continue };
        let zpg = gc.front_z - gc.depth;
        let e = g.frame.to_local(pt);
        let d = e - V3::new(0.0, 0.0, zpg);
        if d.z <= 0.5 {
            continue;
        }
        let b = go.lens.aperture_mm().map(|a| a / 2.0 / d.z).unwrap_or(0.0);
        if (d.x / d.z).abs() > gc.tan_h + b || (d.y / d.z).abs() > gc.tan_v + b {
            continue;
        }
        let pw = g.frame.to_world(V3::new(0.0, 0.0, zpg));
        let dir = pt - pw;
        let len = dir.norm();
        let u = dir * (1.0 / len);
        let mut t = 0.0;
        let mut blocked = false;
        while t < len - 3.0 {
            if solid.contains(pw + u * t) {
                blocked = true;
                break;
            }
            t += 0.5;
        }
        if !blocked {
            seen_by.push(g.name.clone());
        }
    }
    seen_by
}

fn grating_report(f: &Feature, p: &NoseParams) -> Option<GratingReport> {
    let g = f.grating.as_ref()?;
    let c = f.cam.as_ref()?;
    let o = f.optics.as_ref()?;
    let zs = [g.z_g0, g.z_g1, g.z_lock_front];
    let b = bundle_at(f, p, c.pupil, &zs);
    let need_r_lip = b[0].0;
    let need_r = b[1].0.max(b[0].0);
    let need_r_lock = b[2].0;
    let border = g.spec.border;
    let need_square_any = 2.0 * need_r + 2.0 * border;
    let need_square_fixed = 2.0 * b[1].1.max(b[1].2) + 2.0 * border;
    let need_round = 2.0 * need_r + 2.0 * border;
    let assumption = match (if c.depth_assumed { None } else { Some(c.depth) }, c.pupil) {
        (Some(d), Some(_)) => format!("light leaves through the lens's entrance pupil, {} mm behind the lens front (as given)", fmt_num(d)),
        _ => "light may fill the whole lens front (the entrance pupil position is not known; this is the safe, larger answer)".to_string(),
    };
    let with_assumed = match (c.pupil, o.lens.aperture_mm()) {
        (None, Some(a)) => {
            let bb = bundle_at(f, p, Some((c.front_z - c.depth, a / 2.0)), &zs);
            let r = bb[1].0.max(bb[0].0);
            Some((c.depth, 2.0 * r + 2.0 * border, 2.0 * r + 2.0 * border))
        }
        _ => None,
    };
    let ok = need_r <= g.spec.clear_r() + 1e-9 && need_r_lock <= g.lock_in_r + 1e-9;
    let sin1 = g.spec.lines_per_mm * 589.0e-6;
    let first = sin1.clamp(-1.0, 1.0).asin();
    Some(GratingReport {
        camera: f.name.clone(),
        geom: g.clone(),
        assumption,
        need_r,
        need_r_lip,
        need_r_lock,
        need_square_any,
        need_square_fixed,
        need_round,
        with_assumed,
        ok,
        first_order_deg: first / DEG,
        first_order_px: o.lens.focal_mm * first.tan() / o.sensor.pixel_mm(),
    })
}

fn rev3_checks(feats: &[Feature], p: &NoseParams, solid: &Node, lid_plan: Option<&lid::LidPlan>, checks: &mut Vec<Check>, notes: &mut Vec<String>) -> (Vec<SmallWall>, Vec<FibreReport>, Option<GratingReport>) {
    let any_small = feats.iter().any(|f| !f.small.is_empty()) || lid_plan.is_some();
    let mut walls = Vec::new();
    if any_small {
        let plate_node = match lid_plan {
            Some(lp) => lid::plate_node(&lp.plate, p.plate_t),
            None => {
                let pl = base_plate(feats, p);
                Node::cuboid(Frame::world(), V3::new(pl[0], -p.plate_t, pl[2]), V3::new(pl[1], 0.0, pl[3]))
            }
        };
        let mut v = vec![plate_node];
        for f in feats {
            v.extend(f.solids.iter().cloned());
            if let Some(vz) = &f.visor {
                v.push(vz.clone());
            }
        }
        let body = Node::union(v);
        let extra: Vec<SmallCut> = lid_plan.map(|lp| lp.bolts.iter().map(|b| b.cut.clone()).collect()).unwrap_or_default();
        walls = small_walls(feats, &extra, &body, 0.5, -p.plate_t, false, p.small_wall);
        let bolt_min = walls.iter().filter(|w| w.group.starts_with("bolt ")).fold((f64::INFINITY, String::new()), |a, w| if w.min < a.0 { (w.min, format!("{}: {}", w.group, w.against)) } else { a });
        for w in walls.iter().filter(|w| !w.group.starts_with("bolt ")) {
            let what = if w.group.ends_with("fibre") {
                "material round the fibre channel"
            } else if w.group.ends_with("tip") {
                "material round the tip piece's screw holes"
            } else {
                "material round the heater seat and its wire passage"
            };
            checks.push(Check {
                name: format!("{}: {}", w.group.split(' ').next().unwrap_or(""), what),
                ok: w.min >= p.small_wall - 0.1,
                detail: format!("thinnest {:.2} mm ({}), required {} mm; sampled every 0.5 mm", w.min, w.against, fmt_num(p.small_wall)),
            });
        }
        if bolt_min.0.is_finite() {
            checks.push(Check {
                name: "Lid: material round the bolt holes".into(),
                ok: bolt_min.0 >= p.small_wall - 0.1,
                detail: format!("thinnest {:.1} mm ({}), required {} mm", bolt_min.0, bolt_min.1, fmt_num(p.small_wall)),
            });
        }
    }
    if let Some(lp) = lid_plan {
        checks.extend(lp.checks.iter().cloned());
        checks.push(lid::access_check(lp, solid));
        notes.extend(lp.notes.iter().cloned());
    }
    // Heaters.
    for f in feats {
        let Some(h) = &f.heater else { continue };
        if let Some(st) = &f.stack {
            if let Some((_, hi, _)) = st.relief {
                checks.push(Check {
                    name: format!("{}: heater seat clear of the lock-screw relief", f.name),
                    ok: h.seat_back >= hi,
                    detail: format!("the seat starts {:.1} mm in front of the relief (a ring of the lens cavity's own size separates them)", h.seat_back - hi),
                });
            }
        }
        let back = h.frame.moved(V3::new(0.0, -h.passage_r, 0.0)).to_world(V3::new(0.0, 0.0, h.passage_z.0));
        let behind = back.y < -p.plate_t;
        let inside = lid_plan.map(|lp| lp.cutout.sdf(back.x, back.z) < 0.0).unwrap_or(true);
        checks.push(Check {
            name: format!("{}: heater wire passage ends inside the sealed box", f.name),
            ok: behind && inside,
            detail: format!(
                "its back end is {:.1} mm behind the plate's back face{}",
                -p.plate_t - back.y,
                if lid_plan.is_some() { if inside { ", inside the lid cut-out" } else { ", OUTSIDE the lid cut-out" } } else { "" }
            ),
        });
    }
    // Fibres.
    let mut fibres = Vec::new();
    for f in feats {
        let Some(r) = fibre_report(f, feats, p, solid) else { continue };
        let o = f.optics.as_ref().map(|o| (o.sensor.width_px, o.sensor.height_px)).unwrap_or((0, 0));
        let with_tip = f.fibre.as_ref().map_or(false, |g| g.tip.is_some());
        checks.push(Check {
            name: if with_tip { format!("{}: timing light (from the tip piece) in the picture, in the top tenth", f.name) } else { format!("{}: timing-light fibre end in the picture, in the top tenth", f.name) },
            ok: r.in_view && r.in_top_band,
            detail: format!(
                "predicted at column {:.0}, row {:.0} of a {} x {} picture (rows counted from the top; pupil {} mm behind the lens front{}); {}",
                r.col,
                r.row,
                o.0,
                o.1,
                fmt_num(r.depth),
                if r.depth_assumed { ", ASSUMED" } else { "" },
                if r.in_view && r.in_top_band {
                    "in the top tenth".to_string()
                } else if r.in_view {
                    "inside the picture but not in its top tenth".to_string()
                } else {
                    format!(
                        "OUTSIDE the picture: the visor lip is outside the view by design. {}",
                        match r.shortest_visor {
                            Some(l) => format!("A {l:.0} mm visor would put it in view"),
                            None => "No visor length up to 200 mm puts it in view, because the visor flares with the view".to_string(),
                        }
                    )
                }
            ),
        });
        checks.push(Check {
            name: format!("{}: timing-light fibre end not seen by any other camera", f.name),
            ok: r.seen_by.is_empty(),
            detail: if r.seen_by.is_empty() { "no other camera's view (widened by the blob size) has a clear line to it".into() } else { format!("seen by {}", r.seen_by.join(", ")) },
        });
        if let Some(lp) = lid_plan {
            let d = lp.cutout.sdf(r.start.x, r.start.z);
            checks.push(Check {
                name: format!("{}: fibre channel starts inside the lid cut-out", f.name),
                ok: d < 0.0,
                detail: format!("its back end is {:.1} mm inside the cut-out's edge", -d),
            });
        }
        fibres.push(r);
    }
    // Grating.
    let grating = feats.iter().find_map(|f| grating_report(f, p));
    if let Some(g) = &grating {
        let clear = 2.0 * g.geom.spec.clear_r();
        checks.push(Check {
            name: format!("{}: every ray of the view passes through the grating's clear opening", g.camera),
            ok: g.ok,
            detail: format!(
                "the view needs a {:.1} mm circle at the grating ({}); the {} grating gives a {:.1} mm clear circle ({} mm in from each edge, and the grating may be turned to any angle). {}",
                2.0 * g.need_r,
                g.assumption,
                g.geom.spec.describe(),
                clear,
                fmt_num(g.geom.spec.border),
                if g.ok {
                    "It fits".to_string()
                } else {
                    format!(
                        "TOO SMALL by {:.1} mm: a {:.1} mm square (or {:.1} mm round) grating would be needed",
                        g.need_square_any - match g.geom.spec.shape {
                            GratingShape::Square(a) | GratingShape::Round(a) => a,
                        },
                        g.need_square_any,
                        g.need_round
                    )
                }
            ),
        });
    }
    (walls, fibres, grating)
}

// ---------------------------------------------------------------------------
// Output

/// A frame whose x is square to the plane through a camera's centre line and
/// its fibre channel (so a cut there shows the channel along its length,
/// and the heater seat).
fn fibre_section_frame(f: &Feature) -> Option<Frame> {
    let g = f.fibre.as_ref()?;
    let (sp, cp) = g.phi.sin_cos();
    let u = f.frame.ex * cp + f.frame.ey * sp;
    let n = u.cross(f.frame.ez);
    Some(Frame { o: f.frame.o, ex: n, ey: u, ez: f.frame.ez })
}

/// The OpenSCAD source.
pub fn to_scad(plan: &NosePlan, layout: &Layout, version: &str) -> String {
    let p = &plan.params;
    let mut s = String::new();
    s.push_str(if p.fit_check { "// FIT-CHECK version of the front piece (\"nose\"), for 3D printing.\n" } else { "// Front piece (\"nose\") for the four-camera meteor unit.\n" });
    s.push_str(&format!("// Generated by skyplan {version}. Do not edit the numbers here: rerun `skyplan nose`.\n//\n"));
    s.push_str(&format!("// Lens set:    {}\n", layout.lens_summary()));
    s.push_str(&format!("// Arrangement: {}\n", layout.arrangement.describe()));
    if let Some(o) = layout.overlap_target {
        s.push_str(&format!("// Overlap between neighbours: {o:.2} degrees (at the middle of each shared edge)\n"));
    }
    s.push_str(&format!("// Sensor:      {}\n", layout.sensor.describe()));
    s.push_str(&format!("// Lens body:   {}\n", p.lens.name));
    s.push_str(&format!("// Window:      {}\n//\n", p.window.describe()));
    s.push_str("// Coordinates: X right, Y forward (out of the windows), Z up, looking out\n");
    s.push_str("// from behind. Millimetres. The plate's front face is Y = 0.\n//\n");
    if p.fit_check {
        s.push_str("// FIT CHECK ONLY: threads are plain bores, no O-ring groove, clearances are\n");
        s.push_str("// generous. Good for checking that lenses, boards, windows and cables fit\n");
        s.push_str("// and for seeing the angles; NOT for focus, sealing or outdoor use.\n//\n");
    } else {
        s.push_str("// Threads are drawn as plain holes at the thread's minor diameter, marked\n");
        s.push_str("// \"CUT ... HERE\" below; the threads are cut on the real part.\n//\n");
    }
    s.push_str("// Views: set part = \"assembly\" to show lenses, boards and windows in colour,\n");
    s.push_str("// and section = \"C1\" (or another camera) to cut through that camera's centre\n");
    s.push_str("// line. From the command line: -D 'part=\"assembly\"' -D 'section=\"C1\"'.\n");
    if plan.features.iter().any(|f| f.fibre.is_some()) {
        s.push_str("// section = \"C1-fibre\" cuts through C1's centre line and its timing-light fibre\n// channel instead (showing the channel along its length and the heater seat).\n");
    }
    s.push_str("\n");
    if p.fibre.is_some() || p.heater.is_some() || p.grating.is_some() || p.lid.is_some() {
        s.push_str("// Revision 3:");
        if let Some(lp) = &plan.lid {
            s.push_str(&format!(" plate outline and {} bolt holes for the box lid (cut-out and drilling table in the report);", lp.bolts.len()));
        }
        if p.fibre.is_some() {
            s.push_str(" timing-light fibre channels with ribs;");
        }
        if p.heater.is_some() {
            s.push_str(" window heater seats and wire passages;");
        }
        if let Some(g) = &p.grating {
            s.push_str(&format!(" grating seat at {};", g.camera));
        }
        s.push_str("\n// see the report for what each check found.\n\n");
    }
    if p.tip.is_some() || p.c5_lens.is_some() {
        s.push_str("// Revision 4:");
        if p.tip.is_some() {
            s.push_str(" a pad with two M2 tapped holes on the end of each visor for the timing-light tip piece (the tip piece and its light pipe are separate parts, shown with part = \"assembly\");");
        }
        if let Some(l) = &p.c5_lens {
            s.push_str(&format!(" the spectral camera takes its own lens ({}).", l.name));
        }
        s.push_str("\n\n");
    }
    s.push_str("// nose_stl: path of an STL already exported from this file; when set, the\n");
    s.push_str("// pictures use it instead of recomputing the solid (much faster).\n");
    s.push_str("part = \"nose\";\nsection = \"\";\nnose_stl = \"\";\n$fa = 6;\n$fs = 0.8;\n\n");
    s.push_str("module nose() {\n");
    plan.solid.to_scad(2, &mut s);
    s.push_str("}\n\n");
    s.push_str("module parts() {\n");
    for f in &plan.features {
        for part in &f.parts {
            part.to_scad(2, &mut s);
        }
    }
    s.push_str("}\n\n");
    s.push_str("// Keeps the half of the model to the right of the named camera's centre line\n");
    s.push_str("// (the cut plane holds that camera's centre line and its up direction).\n");
    s.push_str("module keep_half(name) {\n");
    for f in &plan.features {
        if f.cam.is_some() {
            s.push_str(&format!("  if (name == \"{}\")\n", f.name));
            Node::cuboid(f.frame, V3::new(-1000.0, -1000.0, -1000.0), V3::new(0.0, 1000.0, 1000.0)).to_scad(4, &mut s);
        }
        if let Some(fr) = fibre_section_frame(f) {
            s.push_str(&format!("  if (name == \"{}-fibre\")\n", f.name));
            Node::cuboid(fr, V3::new(-1000.0, -1000.0, -1000.0), V3::new(0.0, 1000.0, 1000.0)).to_scad(4, &mut s);
        }
    }
    s.push_str("}\n\n");
    for f in &plan.features {
        if let Some(fr) = fibre_section_frame(f) {
            let c = f.frame.to_world(V3::new(0.0, 0.0, 22.0));
            let e = c + fr.ex * 520.0;
            s.push_str(&format!(
                "// section-view {}-fibre: --camera={},{},{},{},{},{}\n",
                f.name,
                csg::n(e.x),
                csg::n(e.y),
                csg::n(e.z),
                csg::n(c.x),
                csg::n(c.y),
                csg::n(c.z)
            ));
        }
        if f.cam.is_some() {
            let c = f.frame.to_world(V3::new(0.0, 0.0, 12.0));
            let e = c + f.frame.ex * 520.0;
            s.push_str(&format!(
                "// section-view {}: --camera={},{},{},{},{},{}\n",
                f.name,
                csg::n(e.x),
                csg::n(e.y),
                csg::n(e.z),
                csg::n(c.x),
                csg::n(c.y),
                csg::n(c.z)
            ));
        }
    }
    s.push_str("\n// render() makes the preview show the finished solid (the preview cannot\n// show this many cuts directly).\n");
    s.push_str("module nose_solid() {\n  if (nose_stl != \"\") import(nose_stl, convexity = 8);\n  else render(convexity = 8) nose();\n}\n\n");
    s.push_str("// In a section only the nose is cut; lenses, boards and windows stay whole.\n");
    s.push_str("if (section == \"\") nose_solid();\nelse intersection() { nose_solid(); keep_half(section); }\nif (part == \"assembly\") parts();\n");
    let mut tail = Vec::new();
    for c in &plan.checks {
        tail.push(format!("{} {}: {}", if c.ok { "PASS" } else { "FAIL" }, c.name, c.detail));
    }
    tail.extend(plan.notes.iter().cloned());
    if !tail.is_empty() {
        s.push_str("\n// Checks by skyplan:\n");
        for t in tail {
            s.push_str(&format!("// {t}\n"));
        }
    }
    s
}

/// The revision 3 sections of the report (empty when none of them is on).
pub fn rev3_md(plan: &NosePlan) -> String {
    let p = &plan.params;
    let mut s = String::new();
    if let Some(lp) = &plan.lid {
        let l = &lp.spec;
        s.push_str("\n## Lid pattern\n\n");
        s.push_str(&format!(
            "- Lid: {} x {} mm (Hammond 1590Z233, long side upright; **PLACEHOLDER** until the real lid is measured). In the nose's coordinates it runs x {:.1} to {:.1}, z {:.1} to {:.1}: the plate's top edge is {} mm below the lid's top edge{}.\n",
            fmt_num(l.width),
            fmt_num(l.height),
            lp.lid[0],
            lp.lid[1],
            lp.lid[2],
            lp.lid[3],
            fmt_num(l.top_gap),
            if l.shift.abs() > 1e-9 { format!(" and its centre {} mm to the right of the lid's centre", fmt_num(l.shift)) } else { ", centred left-right".into() }
        ));
        s.push_str(&format!(
            "- Plate outline: {:.1} x {:.1} mm with {:.1} mm corner radius (x {:.1} to {:.1}, z {:.1} to {:.1}).\n",
            lp.plate.width(),
            lp.plate.height(),
            lp.plate.r,
            lp.plate.x0,
            lp.plate.x1,
            lp.plate.z0,
            lp.plate.z1
        ));
        s.push_str(&format!(
            "- Cut-out in the lid: {:.1} x {:.1} mm, corner radius {:.1} mm (x {:.1} to {:.1}, z {:.1} to {:.1}). It is the smallest rounded rectangle that leaves {} mm round everything that passes through: boards with their cable room, light shrouds, port bosses, and the back ends of the fibre channels and heater-wire passages. Nearest of those: {:.1} mm.\n",
            lp.cutout.width(),
            lp.cutout.height(),
            lp.cutout.r,
            lp.cutout.x0,
            lp.cutout.x1,
            lp.cutout.z0,
            lp.cutout.z1,
            fmt_num(l.cutout_clear),
            lp.cutout_clearance
        ));
        let front = lp.bolts.iter().filter(|b| b.pillar.is_none() && !b.from_inside).count();
        let inside = lp.bolts.iter().filter(|b| b.from_inside).count();
        let pillar = lp.bolts.iter().filter(|b| b.pillar.is_some()).count();
        s.push_str(&format!(
            "- Bolts: {} x {} ({} mm clearance holes in the lid, ISO 273 medium fit), largest gap between neighbours {:.0} mm. {} at the tray pillars: in from the front through plate, gasket and lid, threading into the pillars. {} in from the front with a nut and washer inside the lid. {} put in from inside the lid into a blind {} thread in the plate ({} mm deep, tap drill {} mm), because a pod or visor overhangs them and a tool cannot reach them straight from the front. Every bolt from the front needs a bonded sealing washer under its head: the hole through the plate and lid is otherwise a path for water into the box.\n",
            lp.bolts.len(),
            l.bolt.name,
            fmt_num(l.bolt.clear_d),
            lp.max_gap,
            pillar,
            front,
            inside,
            l.bolt.name,
            fmt_num(lid::tapped_depth(p, l)),
            fmt_num(l.bolt.tap_d)
        ));
        s.push_str(&format!(
            "- Gasket land: at least {} mm of flat gasket between the cut-out and the plate edge and round every hole (the \"land\" is the strip of flat face the gasket is squeezed on).\n",
            fmt_num(l.land)
        ));
        s.push_str(&format!(
            "- The lid's own corner screws are assumed {} mm in from each edge with a {} mm keep-out: both **PLACEHOLDERS**.\n",
            fmt_num(l.corner_inset),
            fmt_num(l.corner_keepout)
        ));
        s.push_str("- Files: the same table as CSV (`*-lid.csv`) and a full-size drilling drawing (`*-lid.svg`, true millimetres, 100 mm scale bar, plate outline dashed). Both are **viewed from outside the lid**.\n\n");
        s.push_str(&lid::table_md(lp));
    }
    if !plan.fibres.is_empty() {
        let fb = p.fibre.clone().unwrap_or_default();
        let r0 = &plan.fibres[0];
        s.push_str("\n## Timing-light fibre channels\n\n");
        s.push_str(&format!(
            "One straight channel per camera, {} mm across for a {} mm plastic optical fibre, parallel to that camera's centre line, from the plate's back face (inside the box) to the inner lip of the camera's visor. The channel runs inside a rib on the outside of the pod. Its last few millimetres open into a groove on the inside of the visor, and the outer end has a {} mm counterbore, {} mm deep, to be filled with adhesive round the fibre: that end is outside the seal, so the channel is a leak path until it is sealed.\n\n",
            fmt_num(fb.bore_d),
            fmt_num(fb.fibre_d),
            fmt_num(fb.cb_d),
            fmt_num(fb.cb_depth)
        ));
        s.push_str(&format!(
            "Where it would show in the picture is worked out from the centre of the lens's entrance pupil (the opening the light appears to come through), taken as {} mm behind the lens front{}. Pixel columns are counted from the left and rows from the top of the picture, assuming the board is mounted upright (row 0 at the top of the sky picture).\n\n",
            fmt_num(r0.depth),
            if r0.depth_assumed { " **(an ASSUMPTION: the real depth is not known; give `--pupil-depth` when it is)**" } else { " (as given with `--pupil-depth`)" }
        ));
        s.push_str("| Camera | Channel starts at (x, y, z) | Ends at the visor lip (x, y, z) | Length (mm) | Aimed at (column, row) | Predicted (column, row) | Blob across (px) | In the picture? | Seen by another camera? | Shortest visor that works |\n|---|---|---|---|---|---|---|---|---|---|\n");
        for r in &plan.fibres {
            s.push_str(&format!(
                "| {} | {:.1}, {:.1}, {:.1} | {:.1}, {:.1}, {:.1} | {:.0} | {:.0}, {:.0} | {:.0}, {:.0} | {} | {} | {} | {} |\n",
                r.name,
                r.start.x,
                r.start.y,
                r.start.z,
                r.end.x,
                r.end.y,
                r.end.z,
                r.length,
                r.aim_col,
                r.aim_row,
                r.col,
                r.row,
                r.blob_px.map(|b| format!("{b:.0}")).unwrap_or_else(|| "f-number not given".into()),
                if r.in_view && r.in_top_band { "yes, top tenth" } else if r.in_view { "yes, but not near the top" } else if r.blob_reaches { "no; the edge of its blob reaches in" } else { "**no**" },
                if r.seen_by.is_empty() { "no".to_string() } else { r.seen_by.join(", ") },
                r.shortest_visor.map(|l| format!("{l:.0} mm")).unwrap_or_else(|| "none up to 200 mm".into())
            ));
        }
        s.push_str("\nFormulas (thin lens focused at infinity, no distortion):\n\n");
        s.push_str("- Position: column = width/2 + f x (sideways offset / distance) / pixel size, row = height/2 - f x (upward offset / distance) / pixel size, with offsets and distance measured from the entrance pupil's centre along the camera's own axes; f = focal length.\n");
        s.push_str("- Blob: an out-of-focus point makes a disc of diameter f x A / s on the sensor, where A = f / N is the entrance pupil's diameter (N the f-number) and s the distance from the pupil to the fibre end along the axis. (A point at distance s focuses f^2 / (s - f) behind the sensor; the light cone of width A is cut by the sensor at that fraction of its length.) Divide by the pixel size for pixels.\n");
        s.push_str(&format!(
            "- How much the answer depends on the pupil depth ({}): {}.\n",
            r0.name,
            r0.sensitivity.iter().map(|(d, c, rw)| format!("{} mm: column {:.0}, row {:.0}", fmt_num(*d), c, rw)).collect::<Vec<_>>().join("; ")
        ));
        if plan.fibres.iter().any(|r| !r.in_view) {
            s.push_str(&format!(
                "\n**The fibre ends are outside the pictures.** The visor is shaped to stay out of the view (it flares with the view plus a margin), so its lip, and a fibre end flush with it, is outside the view whatever its length. To be at the aim point, the end of {}'s fibre would have to stand {:.1} mm in from the visor's inner face at the lip. A straight channel cannot take it there: a straight line from behind the plate to a point inside the view has to pass through the window. Also, a channel parallel to the camera points the fibre's end forwards, away from the lens, so the lens would see only light scattered from the cut end.\n",
                r0.name, r0.reach_needed
            ));
        }
        if let Some(f) = plan.features.iter().find(|f| f.fibre.is_some()) {
            let g = f.fibre.as_ref().unwrap();
            s.push_str(&format!(
                "\nThe channel is {:.0} mm long and {} mm across, about {:.0} times as long as it is wide: a deep-hole job (peck drilling, or drilling from both ends). The last {:.1} mm before the lip has less than {} mm of wall towards the inside of the visor, where it opens out as planned.\n",
                g.length,
                fmt_num(fb.bore_d),
                g.length / fb.bore_d,
                g.z_lip - g.z_thin,
                fmt_num(p.small_wall)
            ));
        }
    }
    let heaters: Vec<&Feature> = plan.features.iter().filter(|f| f.heater.is_some()).collect();
    if !heaters.is_empty() {
        let h = p.heater.clone().unwrap_or_default();
        s.push_str("\n## Window heater seats\n\n");
        s.push_str(&format!(
            "A seat {} mm deep (strip {} mm thick plus 0.1 mm) and {} mm long (strip {} mm wide plus 0.2 mm) round the inside of each pod or port, just behind the window, so a flexible strip heater lies flush with the bore. A {} mm wire passage runs from the seat, straight back along the camera's axis at its 6 o'clock side, beside the board pocket, to the back of the pod (inside the box): the wires never cross the seal. No heater part has been chosen; the strip lengths below are what to look for.\n\n",
            fmt_num(h.thick + 0.1),
            fmt_num(h.thick),
            fmt_num(h.width + 0.2),
            fmt_num(h.width),
            fmt_num(h.wire_d)
        ));
        let any_narrow = heaters.iter().any(|f| (f.heater.as_ref().unwrap().width - h.width).abs() > 1e-9);
        if any_narrow {
            s.push_str("| Window | Bore at the seat (mm) | Seat diameter (mm) | Seat from the glass (mm) | Strip length (mm) | Strip width (mm) |\n|---|---|---|---|---|---|\n");
        } else {
            s.push_str("| Window | Bore at the seat (mm) | Seat diameter (mm) | Seat from the glass (mm) | Strip length (mm) |\n|---|---|---|---|---|\n");
        }
        let mut total = 0.0;
        for f in &heaters {
            let hg = f.heater.as_ref().unwrap();
            total += hg.strip_len;
            if any_narrow {
                s.push_str(&format!(
                    "| {} | {:.1} | {:.1} | {:.1} | {:.0} | {}{} |\n",
                    f.name,
                    2.0 * hg.r_in,
                    2.0 * hg.r_seat,
                    hg.to_glass,
                    hg.strip_len,
                    fmt_num((hg.width * 10.0).round() / 10.0),
                    if (hg.width - h.width).abs() > 1e-9 { " (narrower: no room for more)" } else { "" }
                ));
            } else {
                s.push_str(&format!("| {} | {:.1} | {:.1} | {:.1} | {:.0} |\n", f.name, 2.0 * hg.r_in, 2.0 * hg.r_seat, hg.to_glass, hg.strip_len));
            }
        }
        s.push_str(&format!(
            "\nTotal strip length {:.0} mm for {} windows (strip length = circumference at the middle of the strip's thickness, ends meeting). At the 1 W per window of `head-electronics.md` 8.1 that is about {:.1} W per 100 mm of strip for the camera windows.\n",
            total,
            heaters.len(),
            100.0 / heaters.iter().filter(|f| f.cam.is_some()).map(|f| f.heater.as_ref().unwrap().strip_len).next().unwrap_or(100.0)
        ));
        s.push_str("\n\"From the glass\" is from the front of the seat to the glass's inner face. For the main cameras that is the O-ring groove depth plus the small-wall rule; the heater sits round the front of the lens, and heat reaches the glass through the aluminium pod and the ledge the glass sits on.\n");
        if let Some(f) = heaters.iter().find(|f| f.grating.is_some()) {
            s.push_str(&format!(
                "{}'s seat is further back, behind the grating's shoulder, because the grating carrier and its lock ring take the space just behind that window.\n",
                f.name
            ));
        }
    }
    if let Some(g) = &plan.grating {
        let gg = &g.geom;
        let f = plan.features.iter().find(|f| f.name == g.camera);
        let st = f.and_then(|f| f.stack.as_ref());
        s.push_str(&format!("\n## Grating seat at {}\n\n", g.camera));
        s.push_str(&format!(
            "Grating: {} ({} lines per mm), held in a round **carrier ring** so it can be turned to any angle about the lens axis and then clamped. The other cameras do not change.\n\n",
            gg.spec.describe(),
            fmt_num(gg.spec.lines_per_mm)
        ));
        s.push_str("Along the camera's axis, from the datum face (where the lens flange seats):\n\n");
        if let Some(st) = st {
            s.push_str(&format!("- Lens front: {:.1}\n", st.z_lens_front));
        }
        s.push_str(&format!("- Shoulder the carrier sits on: {:.1} (0.5 mm in front of the lens)\n", gg.z_shoulder));
        s.push_str(&format!("- Carrier lip under the grating: {:.1} to {:.1}, round opening {:.1} mm (the grating's clear opening)\n", gg.z_shoulder, gg.z_g0, 2.0 * gg.lip_r));
        s.push_str(&format!("- Grating: {:.1} to {:.1}, in a pocket in the carrier\n", gg.z_g0, gg.z_g1));
        s.push_str(&format!("- Carrier front face: {:.1}; carrier {:.1} mm across\n", gg.z_carrier_front, gg.carrier_od));
        s.push_str(&format!(
            "- Lock ring (a thin threaded ring with two spanner slots): {:.1} to {:.1}, M{} x {} thread in the pod, opening {:.1} mm\n",
            gg.z_carrier_front,
            gg.z_lock_front,
            fmt_num(gg.thread_major),
            fmt_num(gg.thread_pitch),
            2.0 * gg.lock_in_r
        ));
        if let Some(st) = st {
            s.push_str(&format!("- Window inner face: {:.1}. The lens-to-window gap is {:.1} mm (the other cameras: {} mm).\n", st.z_win_in, gg.gap, fmt_num(p.gap)));
        }
        if (gg.glass_od - p.window.glass_od).abs() > 1e-9 {
            s.push_str(&format!(
                "- **{}'s window is larger**: {} mm glass with an M{} x {} retaining ring, because the lock ring must pass in through the opening under the glass, and with the longer gap the view is wider at the window.\n",
                g.camera,
                fmt_num(gg.glass_od),
                fmt_num(gg.ring_major),
                fmt_num(p.window.ring_pitch)
            ));
        }
        s.push_str(&format!(
            "\nAssembly: with the window out, screw in and lock the lens; drop the grating into the carrier (a square grating fits its pocket four ways) and hold it with four small dabs of neutral-cure silicone at its corners; slide the carrier in onto the shoulder; turn it to the chosen angle (pins in two small holes in its face, or a mark on its rim); hold it there with a pin spanner and tighten the lock ring against it; then fit the window. Nothing passes through the pod wall, so the grating seat adds no leak path.\n\n"
        ));
        s.push_str(&format!(
            "**Does the view pass through the grating?** Assumed clear opening: {} mm in from each edge, so a {:.1} mm circle (the circle matters, not the square, because the grating can be turned to any angle). The rays of the view (the same rays as the view check) need a {:.1} mm circle at the grating's front face, {:.1} mm at the carrier lip and {:.1} mm at the lock ring, assuming {}.\n\n",
            fmt_num(gg.spec.border),
            2.0 * gg.spec.clear_r(),
            2.0 * g.need_r,
            2.0 * g.need_r_lip,
            2.0 * g.need_r_lock,
            g.assumption
        ));
        let size = match gg.spec.shape {
            GratingShape::Square(a) | GratingShape::Round(a) => a,
        };
        if g.ok {
            s.push_str("It fits.\n");
        } else {
            s.push_str(&format!(
                "- **Too small.** Needed: a {:.1} mm square grating if it may be turned to any angle (or {:.1} mm round), {:.1} mm larger than the {} mm given. If it were only ever used square to the picture, a {:.1} mm square would do. The model keeps the {} mm grating as given; nothing was enlarged.\n",
                g.need_square_any,
                g.need_round,
                g.need_square_any - size,
                fmt_num(size),
                g.need_square_fixed,
                fmt_num(size)
            ));
            if let Some((d, sq, _)) = g.with_assumed {
                s.push_str(&format!(
                    "- If the lens's entrance pupil were {} mm behind its front (an ASSUMPTION, not known), the light would be narrower and a {:.1} mm square would be needed{}.\n",
                    fmt_num(d),
                    sq,
                    if sq <= size { ": the given grating would fit" } else { "" }
                ));
            }
        }
        s.push_str(&format!(
            "\n**Sanity figure, first-order image of a 589 nm line** (sodium) for light along the axis: sin(angle) = lines per mm x wavelength = {} x 0.000589 = {:.4}, so the first-order image is {:.2} degrees from the direct image. On the sensor that is f x tan(angle) / pixel size = {:.0} pixels (ideal lens, no distortion; a real wide lens will differ). That fits inside the 3840-pixel width only if the grating's lines run up-down (spreading the colours across the long side), and only when the meteor's direct image is within about {:.0} pixels of the edge the spectrum points away from.\n",
            fmt_num(gg.spec.lines_per_mm),
            gg.spec.lines_per_mm * 589.0e-6,
            g.first_order_deg,
            g.first_order_px,
            (3840.0 - g.first_order_px).max(0.0)
        ));
        let spec_o = f.and_then(|f| f.optics.clone());
        let main_o = plan.features.iter().find(|x| x.cam.is_some()).and_then(|x| x.optics.clone());
        if let (Some(so), Some(mo)) = (spec_o, main_o) {
            let r = crate::spectral::evaluate(&crate::spectral::SpectralCase { label: g.camera.clone(), optics: so.clone(), lines_per_mm: gg.spec.lines_per_mm }, &mo);
            s.push_str(&format!(
                "\n**The whole visible spectrum** ({} lens, from `skyplan spectral`; the same ideal-lens arithmetic, along the picture's middle row): with the direct image at the centre, 400 nm lands {} and 800 nm {} from it. The meteor's direct image can be anywhere in columns {} ({:.0}% of the picture's width) and still have the whole 400-800 nm first order in the picture, spread over about {} at {} nm per pixel (at 589 nm). Rough brightness (ESTIMATE, see `skyplan spectral --help`): the brightest line is about {} magnitudes fainter per pixel than the same meteor in a main camera, so a meteor of about {} or brighter for that line, and {} or brighter for a usable spectrum.\n",
                so.lens.label(),
                r.at_centre[0].1.map(|(_, px)| format!("{px:.0} px")).unwrap_or_else(|| "nowhere".into()),
                r.at_centre[2].1.map(|(_, px)| format!("{px:.0} px")).unwrap_or_else(|| "nowhere (it leaves the grating too steeply)".into()),
                r.usable_cols.map(|(a, b)| format!("{a:.0} to {b:.0}")).unwrap_or_else(|| "none".into()),
                100.0 * r.usable_frac,
                r.band_px.map(|v| format!("{v:.0} px")).unwrap_or_else(|| "-".into()),
                r.nm_per_px.map(|v| format!("{v:.2}")).unwrap_or_else(|| "-".into()),
                r.dm_brightest.map(|v| format!("{v:.1}")).unwrap_or_else(|| "-".into()),
                r.limit_brightest.map(|v| format!("magnitude {v:+.1}")).unwrap_or_else(|| "-".into()),
                r.limit_usable.map(|v| format!("magnitude {v:+.1}")).unwrap_or_else(|| "-".into())
            ));
        }
    }
    s
}

/// The revision 4 sections of the report (empty when the tip piece is off).
pub fn rev4_md(plan: &NosePlan) -> String {
    use crate::tip::{Glow, DIM_LOST, DIM_SLIGHT};
    let p = &plan.params;
    let mut s = String::new();
    let Some(ts) = &p.tip else { return s };
    let rect = |m: Option<[f64; 4]>| m.map(|m| format!("columns {:.0}-{:.0}, rows {:.0}-{:.0}", m[0], m[1], m[2], m[3])).unwrap_or_else(|| "none".into());
    s.push_str("\n## Timing-light tip pieces (revision 4)\n\n");
    s.push_str(&format!(
        "The fibre channels stay as in revision 3: straight, from inside the box to the end of each visor, sealed with adhesive at the outer end. A small separate **tip piece** is screwed to a pad on the end of each visor with two M2 screws. Inside it a clear acrylic (PMMA) **light pipe**, {pw} mm square, with two polished 45-degree faces (a periscope: light reflects off the inside of each face) takes the light from the fibre's end, carries it inwards along an arm and sends it back towards the lens. The pipe's exit face (frosted, facing the lens) is the light the camera sees. The fibre is never bent at the nose. The holder arm is {aw:.1} mm wide and {at} mm thick along the camera axis and stops 0.5 mm past the pipe; make it black (anodised aluminium, or black printed plastic for trials). It is outside the seal and adds no leak path. The arm is placed so the light is on the line from the entrance pupil to the aim point, at the plane of the visor's end.\n\n",
        pw = fmt_num(ts.pipe_w),
        aw = ts.pipe_w + 2.0 * ts.arm_wall,
        at = fmt_num(ts.arm_t)
    ));
    s.push_str("| Camera | Pupil depth used (mm) | Arm reaches in (mm) | Light from the axis (mm) | Glow centre (column, row) | Glow across (px) | Glow width on rows 0-8 (px) | Rectangle to mask | Share of the picture | Dimmed more than 2% (flat-field corrects it) | Seen by another camera? |\n|---|---|---|---|---|---|---|---|---|---|---|\n");
    for r in &plan.tips {
        let g = &r.design;
        s.push_str(&format!(
            "| {} | {}{} | {:.1} | {:.1} | {:.0}, {:.0} | {:.0} | {:.0} | {} | {:.1}%{} | {} | {} |\n",
            r.name,
            fmt_num(r.design_depth),
            if r.depth_assumed { " (ASSUMED)" } else { "" },
            r.reach,
            r.r_tip,
            g.col,
            g.row,
            g.diam,
            g.strip_w,
            rect(g.mask),
            100.0 * g.mask_frac,
            r.copy_frac.map(|c| format!(" + {:.1}% for the grating's copy", 100.0 * c)).unwrap_or_default(),
            rect(g.dim_box),
            if r.seen_by.is_empty() { "no".to_string() } else { r.seen_by.join(", ") }
        ));
    }
    s.push_str(&format!(
        "\nThe rectangle to mask is the glow's part of the picture plus whatever the arm dims by more than {:.0}% (counted as lost sky). Right round the glow the arm blocks the light completely; further out it dims a wider area slightly (by more than {:.0}% inside the rectangle in the next-to-last column, and by less beyond it). That slight dimming is steady vignetting, which GMN's flat field corrects: it costs a little sensitivity there, not sky.\n",
        100.0 * DIM_LOST,
        100.0 * DIM_SLIGHT
    ));
    if let Some(r) = plan.tips.iter().find(|r| r.first_order_px.is_some()) {
        s.push_str(&format!(
            "\n{}'s light passes through the grating, so its picture shows the glow twice: the direct glow (only the grating's zero-order share of the light, perhaps a tenth: ESTIMATE) and a brighter first-order copy about {:.0} px to the side along the spectrum (for a green 525 nm light, ASSUMED colour). Mask both; the timing analyser can use either. Set this light's brightness on the copy the analyser uses.\n",
            r.name,
            r.first_order_px.unwrap_or(0.0)
        ));
    }
    s.push_str("\n**The pupil depth is not known**, and it moves the glow. With the arm as drawn:\n\n| Camera | Pupil depth (mm) | Glow centre (column, row) | Glow across (px) | Glow in the picture | Glow width on rows 0-8 (px) | Rectangle to mask | Arm reach that would put the centre back on the aim row (mm) |\n|---|---|---|---|---|---|---|---|\n");
    for r in &plan.tips {
        for (g, (d, reach)) in r.by_depth.iter().zip(&r.reach_for) {
            s.push_str(&format!(
                "| {} | {} | {:.0}, {:.0} | {:.0} | {} | {:.0} | {:.1}% | {:.1} |\n",
                r.name,
                fmt_num(*d),
                g.col,
                g.row,
                g.diam,
                if g.in_picture() { format!("{:.1}% of the picture", 100.0 * g.disc_frac) } else { "**no**".into() },
                g.strip_w,
                100.0 * g.mask_frac,
                reach
            ));
        }
    }
    s.push_str("\nSo the arm's reach has to follow the real pupil depth: measure it on one lens (all four main lenses are the same) and re-run with `--pupil-depth`; the nose itself does not change, only the separate tip piece. A tip piece with a slot instead of two holes would let the reach be set by eye from a bench photograph.\n");
    if let Some(study) = &plan.tip_study {
        let cam = plan.tips.first().map(|r| r.name.clone()).unwrap_or_default();
        s.push_str(&format!(
            "\n## Timing light: the three candidates compared on {cam} (interfaces.md 10.2)\n\nEach light is put on the line from the entrance pupil to the aim point at the pupil depth used above, at its own distance in front of the lens; then the glow is worked out for pupil depths of 5, 15 and 30 mm. \"Mask\" is the rectangle to take out of GMN's detection (glow plus anything dimmed more than {:.0}%). B and C are not drawn in the nose; their parts are modelled only for these numbers (B: a bare {} mm fibre lying across the gap; C: the same arm as A on a strut that follows the visor's flare forwards).\n\n",
            100.0 * DIM_LOST,
            fmt_num(p.fibre.as_ref().map(|f| f.fibre_d).unwrap_or(2.2))
        ));
        s.push_str("| Candidate | Where | Light in front of the lens front (mm) | Pupil 5 mm: glow centre, across, mask, strip width | Pupil 15 mm | Pupil 30 mm | Seen by another camera? | Blocks another camera's view? |\n|---|---|---|---|---|---|---|---|\n");
        let cell = |g: Option<&Glow>| {
            g.map(|g| {
                format!(
                    "column {:.0}, row {:.0}, {:.0} px, {}",
                    g.col,
                    g.row,
                    g.diam,
                    if g.in_picture() { format!("mask {:.1}%, strip {:.0} px", 100.0 * g.mask_frac, g.strip_w) } else { "not in the picture".into() }
                )
            })
            .unwrap_or_else(|| "-".into())
        };
        for c in study {
            s.push_str(&format!(
                "| {} | {} | {:.1} | {} | {} | {} | {} | {} |\n",
                c.label,
                c.what,
                c.z_ahead,
                cell(c.by_depth.first()),
                cell(c.by_depth.get(1)),
                cell(c.by_depth.get(2)),
                if c.seen_by.is_empty() { "no".to_string() } else { c.seen_by.join(", ") },
                if c.blocks_others.is_empty() { "no".to_string() } else { c.blocks_others.iter().map(|(n, b, t)| format!("{n}: {b} of {t} rays")).collect::<Vec<_>>().join("; ") }
            ));
        }
        s.push('\n');
        for c in study {
            for n in &c.notes {
                s.push_str(&format!("- {}: {}.\n", c.label, n));
            }
        }
        s.push_str(&format!(
            "\nFormula: glow across = f x A / s pixels-worth on the sensor, with A = f / N the entrance pupil's diameter and s the light's distance in front of the pupil. The pupil depth changes s, and s changes the glow's size and where it lands. The nearer the light is to the lens, the larger the glow and the more the unknown pupil depth moves it. Rows above are counted from the top; a negative row means the centre is above the picture. Slight dimming (over {:.0}%) is not counted as lost.\n",
            100.0 * DIM_SLIGHT
        ));
    }
    s
}

/// The Markdown report.
pub fn report_md(plan: &NosePlan, layout: &Layout) -> String {
    let p = &plan.params;
    let mut s = String::new();
    s.push_str(if p.fit_check { "# Front piece (nose): fit-check version\n\n" } else { "# Front piece (nose)\n\n" });
    s.push_str(&format!("- Lens set: {} in a {}\n", layout.lens_summary(), layout.arrangement.describe()));
    if let Some(o) = layout.overlap_target {
        s.push_str(&format!("- Overlap between neighbours: {} degrees at the middle of each shared edge\n", fmt_num(o)));
    }
    s.push_str(&format!("- Lens body: {}\n", p.lens.name));
    if let Some(lb) = &p.c5_lens {
        s.push_str(&format!("- Spectral camera's own lens: {}\n", lb.name));
    }
    s.push_str(&format!("- Window: {}\n", p.window.describe()));
    let w = plan.plate[1] - plan.plate[0];
    let h = plan.plate[3] - plan.plate[2];
    s.push_str(&format!(
        "- Plate: {:.0} mm wide x {:.0} mm tall x {} mm thick; pods and visors stand out {:.0} mm in front of it\n",
        w,
        h,
        fmt_num(p.plate_t),
        plan.front_depth
    ));
    let bs = plan.behind.size();
    s.push_str(&format!(
        "- Needed behind the plate (boards, shrouds and {} mm cable room per board): {:.0} wide x {:.0} tall x {:.0} deep (mm), measured from the plate's back face\n",
        fmt_num(p.board.cable_room),
        bs.x,
        bs.z,
        bs.y
    ));
    s.push_str(&format!(
        "- Spacing of the camera centre lines at the datum faces: {:.0} mm across, {:.0} mm up-down\n",
        plan.pitch.0, plan.pitch.1
    ));
    let lens_mass: f64 = plan.cameras().map(|f| f.lens.as_ref().unwrap_or(&p.lens).mass_g + p.board.mass_g).sum();
    s.push_str(&format!(
        "- Nose volume {:.0} cm3: about {:.0} g in aluminium (2.70 g/cm3), {:.0} g as solid printed PETG (1.27 g/cm3; less at partial infill). Lenses and boards add {:.0} g\n",
        plan.volume_mm3 / 1000.0,
        plan.mass_g(ALUMINIUM_G_CM3),
        plan.mass_g(PETG_G_CM3),
        lens_mass
    ));
    s.push_str(&format!("- Thinnest wall between different cameras or ports: {:.1} mm ({})\n\n", plan.min_wall.0, plan.min_wall.1));
    s.push_str("## Cameras and ports\n\n| Name | What | Turn right (deg) | Tilt up (deg) | Datum centre x, z (mm) | Pod diameter (mm) | View needs at the window's outer face (mm) | Opening under the window (mm) |\n|---|---|---|---|---|---|---|---|\n");
    for f in &plan.features {
        let (pod, win) = match &f.stack {
            Some(st) => (format!("{:.1}", 2.0 * st.r_pod), format!("{:.1} | {:.1}", st.needed_d, st.clear_d)),
            None => ("".into(), " | ".into()),
        };
        s.push_str(&format!(
            "| {} | {} | {:.2} | {:.2} | {:.1}, {:.1} | {} | {} |\n",
            f.name, f.what, f.turn_deg, f.tilt_deg, f.frame.o.x, f.frame.o.z, pod, win
        ));
    }
    s.push_str("\nThe opening under the window (the ledge, or the filter's clear aperture) is behind the glass's outer face, where the light is narrower; the ray check below is what shows the view is clear.\n");
    if let Some(st) = plan.features.iter().find_map(|f| f.stack.as_ref()) {
        s.push_str("\n## One camera, along its centre line\n\nDistances from the datum face (where the lens flange seats), forward positive.\n\n");
        s.push_str(&format!("- Back of the board pocket / circuit board back: {:.2}\n", st.z_pcb_back));
        s.push_str(&format!("- Circuit board front (rests on the shims): {:.2}\n", st.z_pcb_front));
        s.push_str(&format!("- Sensor surface: {:.3} (C-mount flange distance)\n", st.z_sensor));
        s.push_str(&format!("- Pad faces: {:.2} ({} mm of shims between pad and board)\n", st.z_pad, fmt_num(p.shim)));
        s.push_str(&format!("- Back of the datum wall: {:.2}; lens rear reaches {:.2}\n", st.z_wall_back, -p.lens.rear));
        s.push_str(&format!("- Lens thread bore: {:.2} mm (minor diameter; cut {})\n", 2.0 * st.r_thread, p.lens.thread_name));
        s.push_str(&format!("- Lens cavity: {:.1} mm across", 2.0 * st.r_cav));
        if let Some((lo, hi, r)) = st.relief {
            s.push_str(&format!("; lock-screw relief {:.1} mm across from {:.1} to {:.1}", 2.0 * r, lo, hi));
        }
        s.push_str(&format!("\n- Lens front: {:.2}; window inner face {:.2}; window outer face {:.2}; pod front face {:.2}\n", st.z_lens_front, st.z_win_in, st.z_win_out, st.z_face));
        s.push_str(&format!(
            "- Half the diagonal field: {:.2} deg (plus {} deg margin); visor {} mm long over {} degrees of the window\n",
            st.half_diag_deg,
            fmt_num(p.field_margin_deg),
            fmt_num(p.visor_len),
            fmt_num(p.visor_angle)
        ));
    }
    s.push_str(&rev3_md(plan));
    s.push_str(&rev4_md(plan));
    s.push_str("\n## Checks\n\n");
    for c in &plan.checks {
        s.push_str(&format!("- **{}** {}: {}\n", if c.ok { "PASS" } else { "FAIL" }, c.name, c.detail));
    }
    for n in &plan.notes {
        s.push_str(&format!("- {n}\n"));
    }
    s.push_str("\nAll sizes marked as placeholders in the README (\"To measure on the real part\") feed these numbers; re-run with measured values before ordering anything.\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{build, OverlapChoice};
    use crate::optics::{Lens, Sensor};

    fn decided(f: f64, n: f64) -> Layout {
        build(&Sensor::imx678(), &[Lens { focal_mm: f, f_number: Some(n) }], &Arrangement::Grid { rows: 2, cols: 2 }, OverlapChoice::Deg(6.0)).unwrap()
    }

    #[test]
    fn layout_is_recomputed_for_8_5_mm() {
        let l = decided(8.5, 1.5);
        let c1 = &l.cameras[0];
        assert!((c1.yaw_deg + 21.82).abs() < 0.02, "{}", c1.yaw_deg);
        assert!((c1.pitch_deg - 11.26).abs() < 0.02, "{}", c1.pitch_deg);
        let l8 = decided(8.0, 1.4);
        assert!((l8.cameras[0].yaw_deg + 23.28).abs() < 0.02);
        assert!((l8.cameras[0].pitch_deg - 12.11).abs() < 0.02);
        for o in l.overlaps() {
            assert!((o.centre_deg - 6.0).abs() < 0.01);
        }
    }

    #[test]
    fn thread_and_flange_numbers() {
        // 1"-32: basic minor diameter 0.9662 in = 24.54 mm.
        let m = internal_minor(C_MOUNT_MAJOR_MM, C_MOUNT_PITCH_MM);
        assert!((m - 24.541).abs() < 0.01, "{m}");
        assert!((C_MOUNT_FLANGE_MM - 0.69 * 25.4).abs() < 1e-9);
        assert!((internal_minor(46.0, 0.75) - 45.188).abs() < 0.01);
    }

    fn default_plan() -> (Layout, NosePlan) {
        let l = decided(8.5, 1.5);
        let p = NoseParams::default();
        let plan = plan(&l, &p, 2.0).unwrap();
        (l, plan)
    }

    #[test]
    fn default_nose_passes_every_check() {
        let (_, plan) = default_plan();
        for c in &plan.checks {
            assert!(c.ok, "{}: {}", c.name, c.detail);
        }
        assert_eq!(plan.features.len(), 8);
        assert!(plan.min_wall.0 >= 2.7, "{:?}", plan.min_wall);
        for f in plan.cameras() {
            let st = f.stack.as_ref().unwrap();
            assert!((st.z_sensor + 17.526).abs() < 1e-9);
            // Clear opening in the range the specification expects (40-45 mm).
            assert!(st.needed_d > 38.0 && st.needed_d < 47.0, "{}", st.needed_d);
        }
        // Mass is plausible: hundreds of grams of aluminium, not grams or tonnes.
        let m = plan.mass_g(ALUMINIUM_G_CM3);
        assert!(m > 300.0 && m < 5000.0, "{m}");
        assert!(plan.behind.size().y > plan.params.board.cable_room);
    }

    #[test]
    fn the_checks_catch_problems() {
        let (l, plan) = default_plan();
        let p = &plan.params;
        // Move the main cameras closer than the plan allows: the wall check fails.
        let feats = main_features(&l, p, (plan.pitch.0 - 12.0, plan.pitch.1 - 12.0)).unwrap();
        let body = slab_body(&feats, p);
        assert!(feature_walls(&feats, &body, 1.0, f64::NEG_INFINITY).0 < p.wall_min);
        // A visor that does not flare blocks the view.
        let c1 = &plan.features[0];
        let st = c1.stack.as_ref().unwrap();
        let blocker = Node::cyl(c1.frame, st.z_face, st.z_face + 20.0, st.visor_r0 + 5.0);
        let solid = Node::union(vec![plan.solid.clone(), Node::diff(blocker, vec![Node::cyl(c1.frame, st.z_face - 1.0, st.z_face + 21.0, st.visor_r0)])]);
        let (_, blocked, _) = ray_check(c1, &solid, &[], p);
        assert!(blocked > 0);
        // A lens wider than its cavity is caught.
        let mut f2 = c1.clone();
        f2.keep_out.push(Node::cyl(c1.frame, 1.0, 30.0, st.r_cav + 2.0));
        assert!(!keep_out_hits(&[f2], &plan.solid, 1.0).is_empty());
    }

    #[test]
    fn variants_all_plan_cleanly() {
        let l85 = decided(8.5, 1.5);
        let l8 = decided(8.0, 1.4);
        let base = NoseParams::default();
        let cases = vec![
            (l85.clone(), NoseParams { window: WindowSpec::filter46(), pupil_depth: Some(15.0), ..base.clone() }),
            (l8.clone(), NoseParams { lens: LensBody::m118fm08(), window: WindowSpec::filter46(), ..base.clone() }),
            (l8.clone(), NoseParams { lens: LensBody::m118fm08(), ..base.clone() }),
            (l85.clone(), base.fit_check_version()),
            (l85.clone(), NoseParams { extras: Vec::new(), ..base.clone() }),
        ];
        for (l, p) in cases {
            let plan = match plan(&l, &p, 3.0) {
                Ok(x) => x,
                Err(e) => panic!("{} / {:?}: {e}", p.lens.name, p.window.kind),
            };
            for c in &plan.checks {
                assert!(c.ok, "{} {}: {}", p.lens.name, c.name, c.detail);
            }
        }
    }

    #[test]
    fn scad_file_is_complete_and_bad_input_is_refused() {
        let (l, plan) = default_plan();
        let s = to_scad(&plan, &l, "test");
        for c in ["\"C1\"", "\"C2\"", "\"C3\"", "\"C4\"", "CUT 1\"-32 UN-2B HERE", "module nose()", "keep_half"] {
            assert!(s.contains(c), "{c}");
        }
        assert!(!s.contains("NaN") && !s.contains("inf"));
        assert_eq!(s.matches('{').count(), s.matches('}').count());
        assert_eq!(s.matches('[').count(), s.matches(']').count());
        assert_eq!(s.matches('(').count(), s.matches(')').count());
        let bad = NoseParams { wall_min: -1.0, ..NoseParams::default() };
        assert!(super::plan(&l, &bad, 2.0).is_err());
        let bad = NoseParams { gap: f64::NAN, ..NoseParams::default() };
        assert!(super::plan(&l, &bad, 2.0).is_err());
        // A row of four 8 mm cameras is too wide for a flat-plate nose.
        let row = build(&Sensor::imx678(), &[Lens { focal_mm: 8.0, f_number: None }], &Arrangement::Grid { rows: 1, cols: 4 }, OverlapChoice::Auto).unwrap();
        assert!(super::plan(&row, &NoseParams::default(), 2.0).is_err());
        // The 46 mm filter is too small for the CIL521 unless its pupil is known to be near the front.
        let f46 = NoseParams { window: WindowSpec::filter46(), ..NoseParams::default() };
        assert!(super::plan(&l, &f46, 3.0).unwrap_err().contains("clear aperture"));
        assert!(parse_extras("X=window").is_err());
        assert_eq!(parse_extras("none").unwrap().len(), 0);
        assert_eq!(parse_extras(DEFAULT_EXTRAS).unwrap().len(), 4);
        assert!(LensBody::parse("custom:39,40,7,36,24").is_ok());
        assert!(LensBody::parse("custom:10,40,7,36,24").and_then(|b| b.validate()).is_err());
    }

    // ----- Revision 3 -----

    fn rev3_plan() -> &'static (Layout, NosePlan) {
        static PLAN: std::sync::OnceLock<(Layout, NosePlan)> = std::sync::OnceLock::new();
        PLAN.get_or_init(|| {
            let l = decided(8.5, 1.5);
            let p = NoseParams { extras: parse_extras(DEFAULT_EXTRAS_REV3).unwrap(), ..NoseParams::default().revision3() };
            let plan = super::plan(&l, &p, 3.0).unwrap();
            (l, plan)
        })
    }

    fn check<'a>(plan: &'a NosePlan, name: &str) -> &'a Check {
        plan.checks.iter().find(|c| c.name == name).unwrap_or_else(|| panic!("no check called {name}"))
    }

    #[test]
    fn revision_2_is_unchanged_when_revision_3_is_off() {
        let (l, plan) = default_plan();
        assert!(plan.lid.is_none() && plan.fibres.is_empty() && plan.grating.is_none() && plan.small_walls.is_empty());
        assert!(plan.features.iter().all(|f| f.small.is_empty() && f.heater.is_none() && f.fibre.is_none()));
        let s = to_scad(&plan, &l, "test");
        assert!(!s.contains("Revision 3") && !s.contains("fibre") && !s.contains("heater"));
        // Same plate and spacing as the revision 2 example (runs/nose-8mm/nose.md).
        assert_eq!((plan.pitch.0, plan.pitch.1), (83.0, 63.0));
        assert!((plan.plate[1] - plan.plate[0] - 175.0).abs() < 1.0 && (plan.plate[3] - plan.plate[2] - 215.0).abs() < 1.0);
    }

    #[test]
    fn lid_pattern_bolts_land_and_keep_outs() {
        let (_, plan) = rev3_plan();
        let lp = plan.lid.as_ref().unwrap();
        let l = &lp.spec;
        assert!(lp.bolts.len() >= l.min_bolts);
        assert_eq!(lp.bolts.iter().filter(|b| b.pillar.is_some()).count(), 4);
        assert!(lp.max_gap <= l.max_spacing + 0.5, "{}", lp.max_gap);
        for b in &lp.bolts {
            let hr = l.bolt.clear_d / 2.0;
            assert!(lp.cutout.sdf(b.x, b.z) - hr >= l.land - 0.05, "{} land to cut-out", b.label);
            assert!(-lp.plate.sdf(b.x, b.z) - hr >= l.land - 0.05, "{} land to plate edge", b.label);
            if let Some((px, pz)) = b.pillar {
                assert!((b.x - px).hypot(b.z - pz) < 10.0, "{} moved too far", b.label);
            }
        }
        for &(x, z) in &lp.corner_screws {
            assert!(lp.plate.sdf(x, z) >= l.corner_keepout - 0.01);
        }
        for name in [
            "Lid: plate lies on the lid",
            "Lid: corner screws left uncovered",
            "Lid: cut-out clears everything behind the plate",
            "Lid: full gasket land at every bolt",
            "Lid: number and spacing of bolts",
            "Lid: bolts clear of each other",
            "Lid: a bolt at every tray pillar",
            "Lid: bolt heads clear of pods, bosses and visors, with straight tool access",
            "Lid: material round the bolt holes",
        ] {
            let c = check(plan, name);
            assert!(c.ok, "{}: {}", c.name, c.detail);
        }
        // Every boss and board behind the plate is inside the cut-out.
        for f in &plan.features {
            if let Some(e) = &f.board_env {
                let mut v = Vec::new();
                e.surface_points(3.0, &mut v);
                assert!(v.iter().filter(|q| q.y < -plan.params.plate_t).all(|q| lp.cutout.sdf(q.x, q.z) < 0.0));
            }
        }
        // Table and drawing: seen from outside, so the unit's right (+x) is on the left.
        let (u, v) = lp.outside(lp.lid[1], lp.lid[2]);
        assert!(u.abs() < 1e-9 && v.abs() < 1e-9);
        let csv = lid::table_csv(lp);
        assert_eq!(csv.lines().filter(|r| r.starts_with('B')).count(), lp.bolts.len());
        let svg = lid::drawing_svg(lp, "t");
        assert!(svg.contains(&format!("width=\"{:.1}mm\"", l.width + 60.0)) && svg.contains("VIEWED FROM OUTSIDE") && svg.contains("100 mm"));
        assert!(svg.contains("stroke-dasharray") && svg.contains("PLACEHOLDERS"));
    }

    #[test]
    fn lid_checks_catch_problems() {
        let l = decided(8.5, 1.5);
        // A lid too small for the plate, and corner screws that would be covered.
        let p = NoseParams {
            lid: Some(LidSpec { width: 180.0, height: 230.0, corner_keepout: 30.0, ..LidSpec::default() }),
            ..NoseParams::default()
        };
        let plan = super::plan(&l, &p, 3.0).unwrap();
        assert!(!check(&plan, "Lid: plate lies on the lid").ok);
        assert!(!check(&plan, "Lid: corner screws left uncovered").ok);
        // Pillars inside the cut-out are moved out and reported.
        let p = NoseParams { lid: Some(LidSpec { pillars: vec![(-60.0, 0.0)], ..LidSpec::default() }), ..NoseParams::default() };
        let plan = super::plan(&l, &p, 3.0).unwrap();
        let lp = plan.lid.as_ref().unwrap();
        let b = lp.bolts.iter().find(|b| b.pillar.is_some()).unwrap();
        assert!((b.x + 60.0).hypot(b.z) > 5.0 && lp.notes.iter().any(|n| n.contains("moved")));
        assert!(BoltSize::parse("M5").unwrap().clear_d == 5.5 && BoltSize::parse("M7").is_err());
        assert_eq!(parse_pillars("-80,86; 80,86").unwrap().len(), 2);
        assert!(parse_pillars("80").is_err());
    }

    #[test]
    fn fibre_channels_and_where_their_light_lands() {
        let (_, plan) = rev3_plan();
        assert_eq!(plan.fibres.len(), 5);
        for r in &plan.fibres {
            let f = plan.features.iter().find(|f| f.name == r.name).unwrap();
            let g = f.fibre.as_ref().unwrap();
            // The end is at the visor lip, on the inside of the visor, near its top.
            assert!((g.end_local.z - (f.stack.as_ref().unwrap().z_face + plan.params.visor_len)).abs() < 1e-9);
            assert!(g.end_local.y > 0.0);
            // The finding: a visor that clears the view cannot hold the end in view.
            assert!(!r.in_view && r.row < 0.0 && r.shortest_visor.is_none(), "{}: {} {}", r.name, r.col, r.row);
            assert!(r.seen_by.is_empty(), "{} seen by {:?}", r.name, r.seen_by);
            assert!(r.depth_assumed && (r.depth - ASSUMED_PUPIL_DEPTH_MM).abs() < 1e-9);
            assert!(r.blob_px.unwrap() > 300.0 && r.blob_px.unwrap() < 800.0);
            assert!(!check(plan, &format!("{}: timing-light fibre end in the picture, in the top tenth", r.name)).ok);
            let c = check(plan, &format!("{}: material round the fibre channel", r.name));
            assert!(c.ok, "{}", c.detail);
            assert!(check(plan, &format!("{}: fibre channel starts inside the lid cut-out", r.name)).ok);
        }
        // Blob formula: f x A / s, in pixels.
        let o = Optics { sensor: Sensor::imx678(), lens: Lens { focal_mm: 8.5, f_number: Some(1.5) } };
        let (c, r, s, b) = picture_pos(V3::new(0.0, 0.0, 50.0), 10.0, &o).unwrap();
        assert!((c - 1920.0).abs() < 1e-9 && (r - 1080.0).abs() < 1e-9 && (s - 40.0).abs() < 1e-9);
        assert!((b.unwrap() - 8.5 * (8.5 / 1.5) / 40.0 / 0.002).abs() < 1e-6);
        // Up and to the camera's left (local +x) is up and left in the picture.
        let (c, r, _, _) = picture_pos(V3::new(1.0, 1.0, 50.0), 10.0, &o).unwrap();
        assert!(c < 1920.0 && r < 1080.0);
        // Aiming at the top edge of the picture is in the top tenth.
        let (_, r, _, _) = picture_pos(V3::new(0.0, o.tan_half_v() * 40.0 * 0.95, 50.0), 10.0, &o).unwrap();
        assert!(r > 0.0 && r < 216.0);
    }

    #[test]
    fn small_bore_check_catches_a_channel_into_a_lens_cavity() {
        let (_, plan) = rev3_plan();
        let p = &plan.params;
        let mut feats = plan.features.clone();
        let c1 = &feats[0];
        let f = c1.frame.moved(V3::new(0.0, 22.0, 0.0));
        let bad = SmallCut {
            group: "test".into(),
            what: "test channel".into(),
            node: Node::cyl(f, 5.0, 30.0, 1.2),
            side: (f, 5.0, 30.0, 1.2),
            avoid_own: Vec::new(),
            check_outside: false,
        };
        // As another feature's bore, 22 mm from C1's axis: inside C1's lock-screw relief.
        feats.push(Feature { name: "X".into(), small: vec![bad], ..port_feature(&parse_extras("X=window:5").unwrap()[0], (300.0, 300.0), p) });
        let body = slab_body(&feats, p);
        let w = small_walls(&feats, &[], &body, 0.5, -p.plate_t, false, p.small_wall);
        let t = w.iter().find(|w| w.group == "test").unwrap();
        assert!(t.min < 0.0 && t.against.contains("C1"), "{t:?}");
    }

    #[test]
    fn heater_seats_and_wire_passages() {
        let (_, plan) = rev3_plan();
        let p = &plan.params;
        let names: Vec<&str> = plan.features.iter().filter(|f| f.heater.is_some()).map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["C1", "C2", "C3", "C4", "C5", "F1", "L1"]);
        for f in plan.features.iter().filter(|f| f.heater.is_some()) {
            let h = f.heater.as_ref().unwrap();
            assert!((h.r_seat - h.r_in - 0.6).abs() < 1e-9);
            assert!((h.seat_front - h.seat_back - 10.2).abs() < 1e-9);
            assert!(h.to_glass >= p.small_wall - 1e-9);
            let expect = 2.0 * std::f64::consts::PI * (h.r_seat - 0.25);
            assert!((h.strip_len - expect).abs() < 1e-9);
            let c = check(plan, &format!("{}: material round the heater seat and its wire passage", f.name));
            assert!(c.ok, "{}", c.detail);
            assert!(check(plan, &format!("{}: heater wire passage ends inside the sealed box", f.name)).ok);
        }
        // Main camera strip: round a 42.2 mm seat, about 131 mm.
        let c1 = plan.features[0].heater.as_ref().unwrap();
        assert!((c1.strip_len - 131.0).abs() < 1.0, "{}", c1.strip_len);
        assert!(HeaterSpec::parse("10x0.5").is_ok() && HeaterSpec::parse("10").is_err());
    }

    #[test]
    fn grating_seat_and_what_it_lets_through() {
        let (_, plan) = rev3_plan();
        let g = plan.grating.as_ref().unwrap();
        assert_eq!(g.camera, "C5");
        let gg = &g.geom;
        // Stack is in order and the gap grew for C5 only.
        assert!(gg.z_shoulder < gg.z_g0 && gg.z_g0 < gg.z_g1 && gg.z_g1 < gg.z_carrier_front && gg.z_carrier_front < gg.z_lock_front);
        assert!(gg.gap > plan.params.gap + 5.0);
        for f in plan.features.iter().filter(|f| f.name != "C5" && f.stack.is_some()) {
            assert!((f.stack.as_ref().unwrap().z_win_in - f.stack.as_ref().unwrap().z_lens_front - plan.params.gap).abs() < 1e-9);
        }
        // The carrier passes through the lock-ring thread and the opening under the glass.
        assert!(gg.carrier_od < internal_minor(gg.thread_major, gg.thread_pitch));
        assert!(gg.lock_in_r > gg.spec.outer_r());
        // With light filling the lens front, 25 mm is far too small; say how much is needed.
        assert!(!g.ok && g.need_square_any > 40.0 && g.need_square_any < 50.0, "{}", g.need_square_any);
        assert!(!check(plan, "C5: every ray of the view passes through the grating's clear opening").ok);
        // 600 lines/mm at 589 nm: 20.70 degrees, about 1606 pixels for 8.5 mm and 2 um pixels.
        assert!((g.first_order_deg - 20.70).abs() < 0.01, "{}", g.first_order_deg);
        assert!((g.first_order_px - 1606.0).abs() < 2.0, "{}", g.first_order_px);
        // C5's own view is still clear of the nose, its window and its neighbours.
        assert!(check(plan, "C5: full view clear").ok);
        // A narrower bundle (known pupil) and a larger grating: it fits.
        let l = decided(8.5, 1.5);
        let p = NoseParams {
            pupil_depth: Some(15.0),
            grating: GratingSpec::parse("32x32x3").unwrap(),
            extras: parse_extras("C5=camera below").unwrap(),
            ..NoseParams::default()
        };
        let plan2 = super::plan(&l, &p, 3.0).unwrap();
        let g2 = plan2.grating.as_ref().unwrap();
        assert!(g2.ok, "needs {}", g2.need_square_any);
        assert!(GratingSpec::parse("round:25x3").unwrap().unwrap().shape == GratingShape::Round(25.0));
        assert!(GratingSpec::parse("none").unwrap().is_none());
        assert!(GratingSpec::parse("25x20x3").is_err() && GratingSpec::parse("abc").is_err());
        let e = parse_extras("C5=camera below; F1=window:32").unwrap();
        assert_eq!(e[0].side, Some(Side::Below));
        assert_eq!(e[1].side, None);
    }

    // ----- Revision 4 -----

    fn rev4_plan() -> &'static (Layout, NosePlan) {
        static PLAN: std::sync::OnceLock<(Layout, NosePlan)> = std::sync::OnceLock::new();
        PLAN.get_or_init(|| {
            let l = decided(8.5, 1.5);
            let p = NoseParams { extras: parse_extras(DEFAULT_EXTRAS_REV3).unwrap(), ..NoseParams::default().revision4() };
            let plan = super::plan(&l, &p, 3.0).unwrap();
            (l, plan)
        })
    }

    #[test]
    fn revision_4_passes_every_check_and_keeps_the_lid() {
        let (l, plan) = rev4_plan();
        for c in &plan.checks {
            assert!(c.ok, "{}: {}", c.name, c.detail);
        }
        // Same plate, cut-out and bolts as revision 3: the lid pattern does not change.
        let (_, p3) = rev3_plan();
        let (a, b) = (plan.lid.as_ref().unwrap(), p3.lid.as_ref().unwrap());
        assert!((a.plate.width() - b.plate.width()).abs() < 0.05 && (a.plate.height() - b.plate.height()).abs() < 0.05);
        assert!((a.cutout.width() - b.cutout.width()).abs() < 0.05 && a.bolts.len() == b.bolts.len());
        let s = to_scad(plan, l, "test");
        assert!(s.contains("Revision 4") && s.contains("tip piece") && s.contains("\"C1-fibre\""));
        // Revision 3 has no tip pieces and no own lens on C5.
        assert!(p3.tips.is_empty() && p3.tip_study.is_none());
        assert!(p3.features.iter().all(|f| f.tip_obstacle.is_none()));
    }

    #[test]
    fn spectral_camera_gets_its_small_lens_and_the_grating_covers_it() {
        let (_, plan) = rev4_plan();
        let c5 = plan.features.iter().find(|f| f.name == "C5").unwrap();
        let lb = c5.lens.as_ref().unwrap();
        assert!(lb.focus_by_thread && (lb.thread_major - 12.0).abs() < 1e-9 && (lb.focal_mm - 5.9).abs() < 1e-9);
        assert!((c5.optics.as_ref().unwrap().lens.focal_mm - 5.9).abs() < 1e-9);
        let g = plan.grating.as_ref().unwrap();
        // Light may fill the whole (placeholder) lens front and the 25 mm grating still covers every ray.
        assert!(g.ok && 2.0 * g.need_r < 2.0 * g.geom.spec.clear_r(), "{}", g.need_r);
        assert!(check(plan, "C5: every ray of the view passes through the grating's clear opening").ok);
        // C5 is back to the 50 mm window, and its pod is the main cameras' size.
        assert!((g.geom.glass_od - 50.0).abs() < 1e-9);
        // The main cameras keep the CIL521.
        assert!(plan.features.iter().filter(|f| f.name != "C5" && f.cam.is_some()).all(|f| f.lens.as_ref().unwrap().name.contains("CIL521")));
        // C5's heater strip is narrower (no room behind the shoulder for 10 mm) and its wire passage runs beside the board pocket.
        let h = c5.heater.as_ref().unwrap();
        assert!(h.width >= 4.0 && h.width < 10.0, "{}", h.width);
        assert!(h.seat_back > 0.0 && h.passage_r - 1.5 > plan.params.board.size / 2.0 + plan.params.board_clear);
        assert!(check(plan, "C5: material round the heater seat and its wire passage").ok);
        // The lens body is checked: a lens narrower than its thread is refused.
        assert!(LensBody::parse("cil059").unwrap().validate().is_ok());
        let mut bad = LensBody::cil059();
        bad.body_d = 11.0;
        assert!(bad.validate().is_err());
        // The same spectral camera with the 8.5 mm lens and no known pupil is still too big for 25 mm.
        let (_, p3) = rev3_plan();
        assert!(!p3.grating.as_ref().unwrap().ok);
    }

    #[test]
    fn tip_pieces_put_the_light_at_the_top_of_each_picture() {
        let (_, plan) = rev4_plan();
        assert_eq!(plan.tips.len(), 5);
        for r in &plan.tips {
            let f = plan.features.iter().find(|f| f.name == r.name).unwrap();
            let fg = f.fibre.as_ref().unwrap();
            let t = fg.tip.as_ref().unwrap();
            // On the aim line, at the plane of the visor's end, inside the channel.
            assert!((t.emitter_local.z - fg.z_lip).abs() < 1e-9 && t.r_tip < fg.r_b && t.reach > 10.0);
            let fr = plan.fibres.iter().find(|x| x.name == r.name).unwrap();
            assert!(fr.in_view && fr.in_top_band && (fr.row - fr.aim_row).abs() < 1.0 && (fr.col - fr.aim_col).abs() < 1.0);
            assert!(fr.seen_by.is_empty() && r.seen_by.is_empty());
            // Little sky lost, all near the top; a wide enough strip for the analyser.
            let g = &r.design;
            assert!(g.mask_frac + r.copy_frac.unwrap_or(0.0) <= 0.05 && g.mask.unwrap()[3] < 0.3 * 2160.0, "{} {}", r.name, g.mask_frac);
            assert!(g.strip_w >= 100.0);
            // The deeper the pupil, the smaller the glow and the lower it sits.
            assert!(r.by_depth[0].diam > r.by_depth[2].diam && r.by_depth[0].row < r.by_depth[2].row);
            assert!(r.reach_for[0].1 > r.reach_for[2].1);
            assert!(check(plan, &format!("{}: material round the tip piece's screw holes", r.name)).ok);
            assert!(check(plan, &format!("{}: timing light (from the tip piece) in the picture, in the top tenth", r.name)).ok);
        }
        // Only the spectral camera sees the grating's copy of its glow.
        assert!(plan.tips.iter().filter(|r| r.first_order_px.is_some()).count() == 1);
        // The tip pieces are in nobody else's view, and clear of the nose.
        assert!(check(plan, "Lenses, lock screws, boards, cable room and windows clear of the nose").ok);
    }

    #[test]
    fn the_three_candidates_compare_as_expected() {
        let (_, plan) = rev4_plan();
        let st = plan.tip_study.as_ref().unwrap();
        let labels: Vec<&str> = st.iter().map(|c| c.label.as_str()).collect();
        assert_eq!(labels, ["A", "B", "C40", "C80"]);
        let at15 = |c: &crate::tip::Candidate| c.by_depth[1].clone();
        let (a, b, c40, c80) = (at15(&st[0]), at15(&st[1]), at15(&st[2]), at15(&st[3]));
        // Nearer the lens, bigger glow and more sky lost; further out, smaller.
        assert!(b.diam > a.diam && a.diam > c40.diam && c40.diam > c80.diam);
        assert!(b.mask_frac > a.mask_frac && a.mask_frac > c80.mask_frac);
        // All of them are centred on the aim row at the design depth.
        for g in [&a, &b, &c40, &c80] {
            assert!((g.row - 65.0).abs() < 2.0, "{}", g.row);
        }
        // The unknown pupil depth moves B the most and C80 the least.
        let spread = |c: &crate::tip::Candidate| (c.by_depth[2].row - c.by_depth[0].row).abs();
        assert!(spread(&st[1]) > spread(&st[0]) && spread(&st[0]) > spread(&st[3]));
        // B does not fit in the 2 mm gap between lens and window.
        assert!(st[1].notes.iter().any(|n| n.contains("does not fit")));
        // A smaller mask limit is caught by the check.
        let p = NoseParams { tip: Some(TipSpec { max_mask_frac: 0.01, ..TipSpec::default() }), ..plan.params.clone() };
        let mut checks = Vec::new();
        let _ = rev4_checks(&plan.features, &p, &plan.solid, &mut checks);
        assert!(checks.iter().any(|c| c.name == "C1: timing-light tip piece costs little sky" && !c.ok));
    }
}
