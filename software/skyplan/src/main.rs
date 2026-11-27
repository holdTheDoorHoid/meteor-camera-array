//! Command-line front end for skyplan. See `skyplan --help`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};

use skyplan::compare::{self, CompareContext};
use skyplan::earth::{Pointing, Site};
use skyplan::footprint::{self, Scene};
use skyplan::layout::{self, Arrangement, Layout, OverlapChoice};
use skyplan::optics::{fmt_num, parse_lenses, Optics, Sensor};
use skyplan::{chart, kml, nose, overlap, report, windows, Result, VERSION};

#[derive(Parser)]
#[command(
    name = "skyplan",
    version,
    about = "Geometry planner for a multi-camera meteor camera unit.",
    long_about = "Geometry planner for a multi-camera meteor camera unit.\n\n\
Works out where each camera must point for a given set of lenses, how much sky that covers and how sharply, \
which way to aim the unit to overlap existing Global Meteor Network stations, how big each window must be, \
and the shape of the front piece that holds the cameras.\n\n\
Start with:  skyplan layout   (the decided first build: four 8.5 mm f/1.5 lenses in a two-by-two block, 6 degrees overlap)\n\
Then try:    skyplan compare\n\n\
Lenses are written FOCAL/F-NUMBER in millimetres; 4x6/1.7 means four 6 mm f/1.7 lenses, and 2x8/1.6,2x16/1.6 \
is a mixed set (cameras are numbered C1, C2, ... in that order: looking out from behind, C1 upper left, C2 upper \
right, C3 lower left, C4 lower right). All lenses are treated as distortion-free.\n\n\
Every command has its own help:  skyplan layout --help"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Where each camera points for a lens set, and what the cameras cover together.
    Layout(LayoutCmd),
    /// Compare lens sets side by side (6, 8, 16 mm and mixed); writes Markdown and CSV.
    Compare(CompareCmd),
    /// Outline of each camera's view on the meteor layer (100 and 70 km up), as GeoJSON and KML.
    Footprint(FootprintCmd),
    /// Which other stations' views overlap ours, and which way to point for the most overlap.
    Overlap(OverlapCmd),
    /// Clear opening each flat window needs.
    Windows(WindowsCmd),
    /// Write and check an OpenSCAD model of the front piece ("nose") that holds the cameras.
    Nose(NoseCmd),
    /// Check an STL file (such as OpenSCAD's export of the nose): one closed solid? volume and size.
    StlInfo(StlInfoCmd),
    /// Draw a sky chart (SVG) of the cameras' views, optionally with the Sun's yearly range.
    Chart(ChartCmd),
    /// Spectral camera options on paper: where the spectrum lands, nanometres per pixel, how bright a meteor must be (estimates).
    Spectral(SpectralCmd),
}

#[derive(Args)]
struct SpectralCmd {
    /// Spectral camera lenses to compare, FOCAL/F-NUMBER in mm, separated by commas. Default: the 8.5 mm main lens (CIL521), the small 5.9 mm M12 lens (CIL059) and the 8 mm Tamron.
    #[arg(long, default_value = "8.5/1.5,5.9/1.7,8/1.4")]
    lens: String,
    /// Grating densities to compare, lines per mm, separated by commas.
    #[arg(long, default_value = "300,600,1200")]
    lines: String,
    /// The main cameras' lens (for the brightness comparison), FOCAL/F-NUMBER.
    #[arg(long, default_value = "8.5/1.5")]
    main: String,
    /// Sensor: imx678 (default), imx585, imx291, or WIDTHxHEIGHT@PIXEL_UM.
    #[arg(long, default_value = "imx678")]
    sensor: String,
    /// Also write the table to this Markdown file.
    #[arg(long)]
    out: Option<PathBuf>,
}

#[derive(Args, Clone)]
struct LensArgs {
    /// Lenses, one per camera, as FOCAL/F-NUMBER in mm. Default: the decided first build, four Commonlands CIL521 (8.5 mm f/1.5). "4x8/1.4" = four 8 mm f/1.4 (Tamron M118FM08); "2x8/1.6,2x16/1.6" = two 8 mm then two 16 mm. One lens alone is used for every camera.
    #[arg(long, default_value = "4x8.5/1.5")]
    lenses: String,
    /// How the cameras sit: block (two-by-two), row (one-by-four), pair (two side by side), stack (two one above the other), or grid:ROWSxCOLUMNS.
    #[arg(long, default_value = "block")]
    arrangement: String,
    /// Give each camera's offset yourself instead, as RIGHT,UP in degrees, cameras separated by ";". Example: "-28.6,15.8; 28.6,15.8; -28.6,-15.8; 28.6,-15.8".
    #[arg(long, allow_hyphen_values = true)]
    offsets: Option<String>,
    /// Overlap between neighbouring cameras, in degrees (default 6, as decided), or "auto" (8 for 6 mm lenses, scaled with the longest lens: 6 for 8 mm, 3 for 16 mm).
    #[arg(long, default_value = "6", allow_hyphen_values = true)]
    overlap: String,
    /// Sensor: imx678, imx585, imx291, or WIDTHxHEIGHT@PIXEL_MICRONS such as 3840x2160@2.0.
    #[arg(long, default_value = "imx678")]
    sensor: String,
    /// Frames per second, used for the readout index.
    #[arg(long, default_value_t = 25.0)]
    fps: f64,
}

impl LensArgs {
    fn sensor(&self) -> Result<Sensor> {
        Sensor::parse(&self.sensor)
    }
    fn build(&self) -> Result<Layout> {
        if !(self.fps.is_finite() && self.fps > 0.0 && self.fps <= 10_000.0) {
            return Err("frames per second must be between 0 and 10000".into());
        }
        let sensor = self.sensor()?;
        let lenses = parse_lenses(&self.lenses)?;
        let arr = Arrangement::parse(&self.arrangement, self.offsets.as_deref())?;
        let ov = OverlapChoice::parse(&self.overlap)?;
        layout::build(&sensor, &lenses, &arr, ov)
    }
}

#[derive(Args, Clone)]
struct SiteArgs {
    /// Site latitude, degrees (north positive). Default: the example site near Philadelphia.
    #[arg(long, default_value_t = 39.95, allow_hyphen_values = true)]
    lat: f64,
    /// Site longitude, degrees (east positive, so the Americas are negative).
    #[arg(long, default_value_t = -75.16, allow_hyphen_values = true)]
    lon: f64,
    /// Leave out sky below this elevation, degrees.
    #[arg(long, default_value_t = 15.0)]
    min_elev: f64,
}

impl SiteArgs {
    fn site(&self) -> Result<Site> {
        Site::new(self.lat, self.lon)
    }
}

#[derive(Args)]
struct LayoutCmd {
    #[command(flatten)]
    lens: LensArgs,
    /// Also write the report to this Markdown file.
    #[arg(long)]
    out: Option<PathBuf>,
}

#[derive(Args)]
struct CompareCmd {
    /// A lens set to compare, as "LABEL=LENSES@ARRANGEMENT" or "LABEL=LENSES@ARRANGEMENT@OVERLAP". Repeat for more sets. Without any, a built-in list is used: 6 mm block; 8 mm block and row; 16 mm block and row; 2 x 8 + 2 x 16 mm block and row.
    #[arg(long = "set")]
    sets: Vec<String>,
    /// Sensor: imx678, imx585, imx291, or WIDTHxHEIGHT@PIXEL_MICRONS.
    #[arg(long, default_value = "imx678")]
    sensor: String,
    /// Frames per second, used for the readout index.
    #[arg(long, default_value_t = 25.0)]
    fps: f64,
    /// Elevation of the unit's centre line, degrees (for the patch of atmosphere watched). Default 40, as decided; the unit faces north.
    #[arg(long, default_value_t = 40.0)]
    el: f64,
    /// Height of the meteor layer, km.
    #[arg(long, default_value_t = 100.0)]
    height_km: f64,
    #[command(flatten)]
    site: SiteArgs,
    /// Folder for compare.md and compare.csv.
    #[arg(long, default_value = ".")]
    out_dir: PathBuf,
}

#[derive(Args)]
struct FootprintCmd {
    #[command(flatten)]
    lens: LensArgs,
    #[command(flatten)]
    site: SiteArgs,
    /// Compass direction of the unit's centre line, degrees east of true north (0 = north, as decided; 90 = east).
    #[arg(long, default_value_t = 0.0)]
    az: f64,
    /// Elevation of the unit's centre line, degrees above the horizon (40 as decided).
    #[arg(long, default_value_t = 40.0)]
    el: f64,
    /// Heights of the meteor layer, km, comma separated.
    #[arg(long, default_value = "100,70")]
    heights_km: String,
    /// Folder for the GeoJSON and KML files.
    #[arg(long, default_value = ".")]
    out_dir: PathBuf,
    /// Start of the output file names.
    #[arg(long, default_value = "footprint")]
    name: String,
}

#[derive(Args)]
struct OverlapCmd {
    #[command(flatten)]
    lens: LensArgs,
    #[command(flatten)]
    site: SiteArgs,
    /// Folder of other stations' field-of-view KML files (such as GMN's kml_fov files).
    #[arg(long)]
    stations: PathBuf,
    /// Also report this one pointing in detail: compass direction of the centre line, degrees.
    #[arg(long)]
    az: Option<f64>,
    /// Elevation for the detailed pointing, degrees (40 as decided).
    #[arg(long, default_value_t = 40.0)]
    el: f64,
    /// Height of the meteor layer, km. Should match the station files (GMN's are 100 km).
    #[arg(long, default_value_t = 100.0)]
    height_km: f64,
    /// Step between azimuths in the scan, degrees.
    #[arg(long, default_value_t = 5.0)]
    az_step: f64,
    /// Elevations to scan, degrees, comma separated.
    #[arg(long, default_value = "30,40,50,60,70")]
    elevations: String,
    /// Size of the map cells, km.
    #[arg(long, default_value_t = 2.0)]
    cell_km: f64,
    /// Count a station as overlapping when it shares at least this many km^2.
    #[arg(long, default_value_t = 500.0)]
    min_shared_km2: f64,
    /// How many of the best pointings to list.
    #[arg(long, default_value_t = 15)]
    top: usize,
    /// Rank pointings by the area shared with at least one other station ("any") or with at least two ("two"). Near busy areas almost everything is seen by one station, and "two" separates the choices better.
    #[arg(long, default_value = "any")]
    rank_by: String,
    /// Skip the scan of all pointings (only report --az).
    #[arg(long)]
    no_scan: bool,
    /// Folder for overlap.md and overlap-scan.csv.
    #[arg(long, default_value = ".")]
    out_dir: PathBuf,
}

#[derive(Args)]
struct WindowsCmd {
    /// Lenses, as for layout. Only the focal lengths matter here.
    #[arg(long, default_value = "4x8.5/1.5")]
    lenses: String,
    /// Sensor: imx678, imx585, imx291, or WIDTHxHEIGHT@PIXEL_MICRONS.
    #[arg(long, default_value = "imx678")]
    sensor: String,
    /// Widest the light can be at the lens front, mm. Default 36.5: the inside of the Commonlands CIL521's M37 x 0.5 filter thread (an M12 lens barrel is about 14).
    #[arg(long, default_value_t = 36.5)]
    front_diameter: f64,
    /// Distance from the lens front to the inside of the window, mm.
    #[arg(long, default_value_t = 2.0)]
    distance: f64,
    /// Window glass thickness, mm.
    #[arg(long, default_value_t = 3.0)]
    glass: f64,
    /// Extra clearance all round, mm.
    #[arg(long, default_value_t = 1.5)]
    margin: f64,
}

#[derive(Args)]
struct NoseCmd {
    #[command(flatten)]
    lens: LensArgs,
    /// Output OpenSCAD file.
    #[arg(long, default_value = "nose.scad")]
    out: PathBuf,
    /// Also write the report (sizes, mass, checks) to this Markdown file.
    #[arg(long)]
    report: Option<PathBuf>,
    /// Lens body: cil521 (Commonlands, 8.5 mm f/1.5), m118fm08 (Tamron, 8 mm f/1.4), or custom:DIAMETER,LENGTH,REAR,FRONT_CLEAR,SCREW_R in mm.
    #[arg(long, default_value = "cil521")]
    lens_body: String,
    /// Window: glass50 (50 mm round glass, O-ring, retaining ring) or filter46 (46 mm screw-in camera filter).
    #[arg(long, default_value = "glass50")]
    window: String,
    /// Extra ports, as NAME=camera, NAME=window:CLEAR_MM or NAME=opening:DIAMETER_MM, optionally @TURN,TILT and a word saying which way from the middle to look for room (below, above, left, right), separated by ";". "none" for no extras. Default: "C5=camera; F1=window:32; L1=window:12; S1=opening:14" (with --rev3: "C5=camera below; ...", so the spectral camera stays below the others).
    #[arg(long, allow_hyphen_values = true)]
    extras: Option<String>,
    /// Write the simplified, 3D-printable fit-check version instead (no threads, generous clearances).
    #[arg(long)]
    fit_check: bool,
    /// Camera board size (square), mm.
    #[arg(long, default_value_t = 38.0)]
    board: f64,
    /// Board corner holes: centres on a square of this side, mm (33.6 on the Videology 801-IP-678 drawing).
    #[arg(long, default_value_t = 33.6)]
    hole_square: f64,
    /// From the front of the board's circuit board to the sensor surface, mm. PLACEHOLDER: measure the real board.
    #[arg(long, default_value_t = 1.8)]
    sensor_height: f64,
    /// Room left behind each board for its cable and connector, mm.
    #[arg(long, default_value_t = 30.0)]
    cable_room: f64,
    /// From the lens front to the window, mm.
    #[arg(long, default_value_t = 2.0)]
    gap: f64,
    /// Least material between the bores of different cameras and ports, mm.
    #[arg(long, default_value_t = 3.0)]
    wall: f64,
    /// Plate thickness, mm.
    #[arg(long, default_value_t = 8.0)]
    plate: f64,
    /// Visor (rain-and-sun lip) length in front of each window, mm. 0 for none.
    #[arg(long, default_value_t = 20.0)]
    visor: f64,
    /// Entrance pupil depth behind the lens front, mm, if known. Without it the light is assumed to fill the whole lens front (safe, larger windows).
    #[arg(long)]
    pupil_depth: Option<f64>,
    /// Grid step for the volume (mass) estimate, mm.
    #[arg(long, default_value_t = 1.0)]
    volume_step: f64,

    /// Nose revision 3: switch on all four additions below (lid pattern, timing-light fibre channels, window heater seats, grating seat), each with its defaults. Without this (or the separate switches) the nose is drawn as revision 2 (with one small fix to the light-bundle envelope, see the README).
    #[arg(long, help_heading = "Revision 3")]
    rev3: bool,
    /// Lid pattern: bolt holes round the plate, the lid cut-out, a drilling table (FILE-lid.csv) and a full-size drilling drawing (FILE-lid.svg) next to the .scad file.
    #[arg(long, help_heading = "Revision 3")]
    lid: bool,
    /// Box lid size, WIDTHxHEIGHT in mm (Hammond 1590Z233 with its long side upright). PLACEHOLDER until the real lid is measured.
    #[arg(long, default_value = "230x280", help_heading = "Revision 3")]
    lid_size: String,
    /// How far the plate's top edge sits below the lid's top edge, mm (8 as in hardware/layout/head-layout.scad).
    #[arg(long, default_value_t = 8.0, help_heading = "Revision 3")]
    lid_top_gap: f64,
    /// How far the plate's centre sits to the right of the lid's centre (looking out from behind), mm. 0 = centred.
    #[arg(long, default_value_t = 0.0, allow_hyphen_values = true, help_heading = "Revision 3")]
    lid_shift: f64,
    /// Lid's own corner screws: their centres are this far in from each lid edge, mm. PLACEHOLDER, not measured.
    #[arg(long, default_value_t = 10.0, help_heading = "Revision 3")]
    lid_screw_inset: f64,
    /// Keep-out radius round each lid corner screw that the plate must not cover, mm. PLACEHOLDER, not measured.
    #[arg(long, default_value_t = 12.0, help_heading = "Revision 3")]
    lid_screw_keepout: f64,
    /// Plate-to-lid bolt size: M3, M4, M5, M6 or M8 (clearance holes to ISO 273, medium fit).
    #[arg(long, default_value = "M5", help_heading = "Revision 3")]
    lid_bolt: String,
    /// Gasket land: the least width of flat gasket between the lid cut-out and the plate edge, and round every bolt hole, mm.
    #[arg(long, default_value_t = 10.0, help_heading = "Revision 3")]
    gasket_land: f64,
    /// Room left between the lid cut-out and anything that passes through it (boards, shrouds, cables, port bosses), mm.
    #[arg(long, default_value_t = 2.0, help_heading = "Revision 3")]
    cutout_clear: f64,
    /// Tray pillar positions, where four of the bolts go: X,Z pairs in the nose's coordinates (mm, X right and Z up looking out from behind), separated by ';'.
    #[arg(long, default_value = "-80,86; 80,86; -80,-113; 80,-113", allow_hyphen_values = true, help_heading = "Revision 3")]
    pillars: String,
    /// Largest distance between neighbouring bolts, mm.
    #[arg(long, default_value_t = 80.0, help_heading = "Revision 3")]
    bolt_spacing: f64,
    /// Least number of plate-to-lid bolts.
    #[arg(long, default_value_t = 8, help_heading = "Revision 3")]
    min_bolts: usize,
    /// Timing-light fibre channels: one straight hole per camera from the back of the plate to the inner lip of its visor.
    #[arg(long, help_heading = "Revision 3")]
    fibres: bool,
    /// Fibre channel diameter, mm (2.4 for a 2.2 mm plastic optical fibre).
    #[arg(long, default_value_t = 2.4, help_heading = "Revision 3")]
    fibre_bore: f64,
    /// Fibre outside diameter, mm.
    #[arg(long, default_value_t = 2.2, help_heading = "Revision 3")]
    fibre: f64,
    /// Where along the top of the picture to aim the fibre: 0 = top centre, 1 = top corner (on the side away from the middle of the unit).
    #[arg(long, default_value_t = 0.5, help_heading = "Revision 3")]
    fibre_across: f64,
    /// How far below the top edge of the picture to aim, as a percentage of the picture height (0 to 10).
    #[arg(long, default_value_t = 3.0, help_heading = "Revision 3")]
    fibre_row: f64,
    /// Least material round the fibre channels, heater seats, wire passages and bolt holes, mm.
    #[arg(long, default_value_t = 1.5, help_heading = "Revision 3")]
    small_wall: f64,
    /// Window heater seats: a shallow seat for a flexible strip heater just behind each of the seven windows (C1-C5, F1, L1), with a wire passage to the back.
    #[arg(long, help_heading = "Revision 3")]
    heaters: bool,
    /// Heater strip size, WIDTHxTHICKNESS in mm. No heater part has been chosen yet.
    #[arg(long, default_value = "10x0.5", help_heading = "Revision 3")]
    heater: String,
    /// Heater wire passage diameter, mm.
    #[arg(long, default_value_t = 3.0, help_heading = "Revision 3")]
    heater_wire: f64,
    /// Grating seat in front of C5's lens: SIDExSIDExTHICK for a square grating (25x25x3, the Edmund Optics part on the shopping list), round:DIAMETERxTHICK for a round one, or none. With --rev3 the default is 25x25x3.
    #[arg(long, help_heading = "Revision 3")]
    grating: Option<String>,
    /// Unusable edge of the grating all round, mm: the clear opening is this much in from each edge.
    #[arg(long, default_value_t = 1.5, help_heading = "Revision 3")]
    grating_border: f64,
    /// Grating lines per mm (for the sanity figure of where a 589 nm line lands).
    #[arg(long, default_value_t = 600.0, help_heading = "Revision 3")]
    grating_lines: f64,

    /// Nose revision 4: everything in revision 3, plus a timing-light tip piece at each visor lip (so the light is in the picture) and the small M12 lens (Commonlands CIL059, 5.9 mm f/1.7) on the spectral camera C5 (so the 25 mm grating covers its view). See runs/nose-8mm-v4/.
    #[arg(long, help_heading = "Revision 4")]
    rev4: bool,
    /// Timing-light tip piece only (needs --fibres): a small part bolted to the end of each visor that carries the light inwards with a clear acrylic light pipe and shines it back at the lens from the top edge of the picture.
    #[arg(long, help_heading = "Revision 4")]
    tip: bool,
    /// Lens body for the spectral camera C5 when it differs from the main cameras: cil059 (5.9 mm f/1.7, M12 screw-in), cil521, m118fm08, or same. With --rev4 the default is cil059.
    #[arg(long, help_heading = "Revision 4")]
    c5_lens: Option<String>,
    /// Entrance pupil depth of C5's own lens behind its front, mm, if known (each lens has its own; --pupil-depth is for the main lenses).
    #[arg(long, help_heading = "Revision 4")]
    c5_pupil_depth: Option<f64>,
    /// Largest share of each camera's picture the timing light may cost (the masked rectangle), percent.
    #[arg(long, default_value_t = 5.0, help_heading = "Revision 4")]
    tip_max_mask: f64,
}

impl NoseCmd {
    /// The revision 3 parts asked for on the command line.
    fn rev3(&self, p: &mut nose::NoseParams) -> Result<()> {
        let rev3 = self.rev3 || self.rev4;
        if rev3 || self.lid {
            let (w, h) = self
                .lid_size
                .to_ascii_lowercase()
                .split_once('x')
                .and_then(|(a, b)| Some((a.trim().parse::<f64>().ok()?, b.trim().parse::<f64>().ok()?)))
                .ok_or_else(|| format!("could not read the lid size \"{}\"; write WIDTHxHEIGHT in mm, such as 230x280", self.lid_size))?;
            p.lid = Some(nose::LidSpec {
                width: w,
                height: h,
                top_gap: self.lid_top_gap,
                shift: self.lid_shift,
                corner_inset: self.lid_screw_inset,
                corner_keepout: self.lid_screw_keepout,
                bolt: nose::BoltSize::parse(&self.lid_bolt)?,
                land: self.gasket_land,
                cutout_clear: self.cutout_clear,
                pillars: nose::parse_pillars(&self.pillars)?,
                max_spacing: self.bolt_spacing,
                min_bolts: self.min_bolts,
            });
        }
        if rev3 || self.fibres {
            p.fibre = Some(nose::FibreSpec { bore_d: self.fibre_bore, fibre_d: self.fibre, across: self.fibre_across, row: self.fibre_row / 100.0, ..nose::FibreSpec::default() });
        }
        if rev3 || self.heaters {
            p.heater = Some(nose::HeaterSpec { wire_d: self.heater_wire, ..nose::HeaterSpec::parse(&self.heater)? });
        }
        let g = match (&self.grating, rev3) {
            (Some(s), _) => nose::GratingSpec::parse(s)?,
            (None, true) => Some(nose::GratingSpec::default()),
            (None, false) => None,
        };
        p.grating = g.map(|g| nose::GratingSpec { border: self.grating_border, lines_per_mm: self.grating_lines, ..g });
        p.small_wall = self.small_wall;
        if self.rev4 || self.tip {
            p.tip = Some(nose::TipSpec { max_mask_frac: self.tip_max_mask / 100.0, ..nose::TipSpec::default() });
        }
        p.c5_lens = match (self.c5_lens.as_deref(), self.rev4) {
            (Some("same"), _) | (None, false) => None,
            (Some(s), _) => Some(nose::LensBody::parse(s)?),
            (None, true) => Some(nose::LensBody::cil059()),
        };
        p.c5_pupil_depth = self.c5_pupil_depth;
        Ok(())
    }
}

#[derive(Args)]
struct StlInfoCmd {
    /// STL file (ASCII or binary).
    file: PathBuf,
}

#[derive(Args)]
struct ChartCmd {
    #[command(flatten)]
    lens: LensArgs,
    #[command(flatten)]
    site: SiteArgs,
    /// Compass direction of the unit's centre line, degrees east of true north (0 = north, as decided).
    #[arg(long, default_value_t = 0.0)]
    az: f64,
    /// Elevation of the unit's centre line, degrees (40 as decided).
    #[arg(long, default_value_t = 40.0)]
    el: f64,
    /// Show the Sun's yearly range and list when it enters each camera's view.
    #[arg(long)]
    sun: bool,
    /// Widen each view by this many degrees when checking for the Sun.
    #[arg(long, default_value_t = 0.0)]
    sun_margin: f64,
    /// Output SVG file.
    #[arg(long, default_value = "chart.svg")]
    out: PathBuf,
}

fn write_file(path: &Path, content: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| format!("cannot create the folder {}: {e}", parent.display()))?;
        }
    }
    std::fs::write(path, content).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn parse_list(s: &str, what: &str) -> Result<Vec<f64>> {
    let mut v = Vec::new();
    for t in s.split(',').map(str::trim).filter(|t| !t.is_empty()) {
        let x: f64 = t.parse().map_err(|_| format!("could not read \"{t}\" in the {what} list; give numbers separated by commas"))?;
        if !x.is_finite() {
            return Err(format!("\"{t}\" in the {what} list is not a number"));
        }
        v.push(x);
    }
    if v.is_empty() || v.len() > 50 {
        return Err(format!("give between 1 and 50 values for the {what} list"));
    }
    Ok(v)
}

fn run(cli: Cli) -> Result<()> {
    match cli.cmd {
        Cmd::Layout(c) => {
            let l = c.lens.build()?;
            let text = report::layout_text(&l, c.lens.fps);
            print!("{text}");
            if let Some(p) = c.out {
                write_file(&p, &text)?;
                eprintln!("Wrote {}", p.display());
            }
        }
        Cmd::Compare(c) => {
            let sensor = Sensor::parse(&c.sensor)?;
            if !(c.fps.is_finite() && c.fps > 0.0) {
                return Err("frames per second must be positive".into());
            }
            if !(0.0..=90.0).contains(&c.el) {
                return Err("elevation must be between 0 and 90 degrees".into());
            }
            let sets = if c.sets.is_empty() {
                compare::default_sets()
            } else {
                c.sets.iter().map(|s| compare::parse_set(s)).collect::<Result<Vec<_>>>()?
            };
            let ctx = CompareContext { sensor, fps: c.fps, site: c.site.site()?, el_deg: c.el, height_km: c.height_km, min_elev_deg: c.site.min_elev };
            let rows = compare::run(&sets, &ctx)?;
            let md = compare::to_markdown(&rows, &ctx);
            let csv = compare::to_csv(&rows, &ctx);
            print!("{md}");
            let pm = c.out_dir.join("compare.md");
            let pc = c.out_dir.join("compare.csv");
            write_file(&pm, &md)?;
            write_file(&pc, &csv)?;
            eprintln!("Wrote {} and {}", pm.display(), pc.display());
        }
        Cmd::Footprint(c) => {
            let l = c.lens.build()?;
            let site = c.site.site()?;
            let pointing = Pointing::new(c.az, c.el)?;
            let heights = parse_list(&c.heights_km, "heights")?;
            let mut fps = Vec::new();
            for h in &heights {
                let scene = Scene::new(site, pointing, *h, c.site.min_elev)?;
                fps.push(footprint::compute(&l, &scene, true));
            }
            print!("{}", report::footprint_text(&fps, &l));
            let safe_name: String = c.name.chars().filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_')).collect();
            if safe_name.is_empty() {
                return Err("--name must contain letters or digits".into());
            }
            for f in &fps {
                let title = format!(
                    "{} {} at az {} el {}, {} km",
                    l.lens_summary(),
                    l.arrangement.short(),
                    fmt_num(pointing.az_deg),
                    fmt_num(pointing.el_deg),
                    fmt_num(f.scene.height_km)
                );
                let base = format!("{}-{}km", safe_name, fmt_num(f.scene.height_km));
                let pg = c.out_dir.join(format!("{base}.geojson"));
                let pk = c.out_dir.join(format!("{base}.kml"));
                write_file(&pg, &footprint::to_geojson(f, &title))?;
                write_file(&pk, &footprint::to_kml(f, &title))?;
                eprintln!("Wrote {} and {}", pg.display(), pk.display());
            }
        }
        Cmd::Overlap(c) => {
            let l = c.lens.build()?;
            let site = c.site.site()?;
            if !(c.az_step.is_finite() && c.az_step >= 0.5 && c.az_step <= 180.0) {
                return Err("--az-step must be between 0.5 and 180 degrees".into());
            }
            if !(c.min_shared_km2.is_finite() && c.min_shared_km2 >= 0.0) {
                return Err("--min-shared-km2 must be zero or more".into());
            }
            let elevations = parse_list(&c.elevations, "elevations")?;
            let (stations, skipped) = kml::load_dir(&c.stations, &kml::Limits::default())?;
            if stations.is_empty() {
                return Err(format!("no usable station files in {} ({} skipped)", c.stations.display(), skipped.len()));
            }
            let mut alts: Vec<f64> = stations.iter().filter_map(|s| s.median_alt_m).collect();
            alts.sort_by(|a, b| a.total_cmp(b));
            let heights_note = alts.get(alts.len() / 2).and_then(|&m| {
                let mk = m / 1000.0;
                if (mk - c.height_km).abs() > 5.0 {
                    Some(format!("WARNING: the station files are drawn at about {mk:.0} km but this run uses {} km; the shapes will not line up. Use --height-km {mk:.0}.", fmt_num(c.height_km)))
                } else {
                    Some(format!("The station files are drawn at about {mk:.0} km height."))
                }
            });
            let base = Scene::new(site, Pointing::new(c.az.unwrap_or(0.0), c.el)?, c.height_km, c.site.min_elev)?;
            let idx = overlap::build_index(&stations, &site, c.height_km, c.site.min_elev, c.cell_km)?;
            let single = match c.az {
                Some(_) => Some(overlap::evaluate(&l, &idx, &base)),
                None => None,
            };
            let scan = if c.no_scan {
                Vec::new()
            } else {
                let n = (360.0 / c.az_step).round().max(1.0) as usize;
                let az: Vec<f64> = (0..n).map(|k| k as f64 * c.az_step).filter(|a| *a < 360.0).collect();
                let rank = match c.rank_by.trim().to_ascii_lowercase().as_str() {
                    "any" | "1" | "one" => overlap::RankBy::Any,
                    "two" | "2" => overlap::RankBy::Two,
                    _ => return Err("--rank-by must be \"any\" or \"two\"".into()),
                };
                overlap::scan(&l, &idx, &base, &az, &elevations, c.min_shared_km2, rank)?
            };
            let mut text = report::overlap_text(&idx, &skipped, heights_note, single.as_ref(), &scan, c.top, c.min_shared_km2);
            text.push_str(&format!("Lens set: {} in a {}. Site {}, {}. Sky below {} degrees left out.\n", l.lens_summary(), l.arrangement.describe(), fmt_num(site.lat_deg), fmt_num(site.lon_deg), fmt_num(c.site.min_elev)));
            print!("{text}");
            let pm = c.out_dir.join("overlap.md");
            write_file(&pm, &text)?;
            eprintln!("Wrote {}", pm.display());
            if !scan.is_empty() {
                let mut csv = String::from("azimuth_deg,elevation_deg,our_km2,shared_any_km2,shared_two_km2,share,stations_sharing\n");
                let mut sorted = scan.clone();
                sorted.sort_by(|a, b| a.pointing.el_deg.total_cmp(&b.pointing.el_deg).then(a.pointing.az_deg.total_cmp(&b.pointing.az_deg)));
                for r in &sorted {
                    csv.push_str(&format!(
                        "{},{},{:.0},{:.0},{:.0},{:.4},{}\n",
                        fmt_num(r.pointing.az_deg),
                        fmt_num(r.pointing.el_deg),
                        r.our_km2,
                        r.seen_any_km2,
                        r.seen_two_km2,
                        r.shared_fraction(),
                        r.stations_over(c.min_shared_km2)
                    ));
                }
                let pc = c.out_dir.join("overlap-scan.csv");
                write_file(&pc, &csv)?;
                eprintln!("Wrote {}", pc.display());
            }
        }
        Cmd::Windows(c) => {
            let sensor = Sensor::parse(&c.sensor)?;
            let lenses = parse_lenses(&c.lenses)?;
            let mut seen = Vec::new();
            println!("# Window clear openings\n");
            println!(
                "Lens front {} mm across, {} mm from the window, glass {} mm thick, {} mm margin all round. Window square to the camera.\n",
                fmt_num(c.front_diameter),
                fmt_num(c.distance),
                fmt_num(c.glass),
                fmt_num(c.margin)
            );
            println!("| Lens | Diagonal field (deg) | Clear opening needed (mm) |\n|---|---|---|");
            for l in lenses {
                if seen.contains(&l.focal_mm) {
                    continue;
                }
                seen.push(l.focal_mm);
                let o = Optics { sensor: sensor.clone(), lens: l };
                let w = windows::WindowInput {
                    front_diameter_mm: c.front_diameter,
                    distance_mm: c.distance,
                    glass_mm: c.glass,
                    margin_mm: c.margin,
                    diagonal_deg: o.fov_d_deg(),
                };
                w.validate()?;
                println!("| {} mm | {:.1} | {:.1} |", fmt_num(l.focal_mm), o.fov_d_deg(), w.clear_opening_mm());
            }
            println!("\nFormula: lens front + 2 x (distance + glass) x tan(half the diagonal field) + 2 x margin. Conservative: uses the whole lens front, and ignores the slight narrowing of the beam inside the glass. Ideal lenses; a distorted wide lens needs its real field here.");
        }
        Cmd::Nose(c) => {
            let l = c.lens.build()?;
            let mut board = nose::BoardSpec::default();
            board.size = c.board;
            board.hole_square = c.hole_square;
            board.sensor_above_pcb = c.sensor_height;
            board.cable_room = c.cable_room;
            let mut p = nose::NoseParams {
                lens: nose::LensBody::parse(&c.lens_body)?,
                board,
                window: nose::WindowSpec::parse(&c.window)?,
                extras: nose::parse_extras(c.extras.as_deref().unwrap_or(if c.rev3 || c.rev4 || c.grating.is_some() { nose::DEFAULT_EXTRAS_REV3 } else { nose::DEFAULT_EXTRAS }))?,
                gap: c.gap,
                wall_min: c.wall,
                plate_t: c.plate,
                visor_len: c.visor,
                pupil_depth: c.pupil_depth,
                ..nose::NoseParams::default()
            };
            c.rev3(&mut p)?;
            if c.fit_check {
                p = p.fit_check_version();
            }
            let plan = nose::plan(&l, &p, c.volume_step)?;
            let scad = nose::to_scad(&plan, &l, VERSION);
            let md = nose::report_md(&plan, &l);
            write_file(&c.out, &scad)?;
            if let Some(lp) = &plan.lid {
                let stem = c.out.with_extension("");
                let csv = PathBuf::from(format!("{}-lid.csv", stem.display()));
                let svg = PathBuf::from(format!("{}-lid.svg", stem.display()));
                write_file(&csv, &skyplan::lid::table_csv(lp))?;
                write_file(&svg, &skyplan::lid::drawing_svg(lp, &format!("Box lid drilling drawing for the nose plate ({})", l.lens_summary())))?;
                eprintln!("Wrote {} and {}", csv.display(), svg.display());
            }
            print!("{md}");
            if let Some(r) = &c.report {
                write_file(r, &md)?;
                eprintln!("Wrote {}", r.display());
            }
            eprintln!("Wrote {}. Check it in OpenSCAD with scripts/check-openscad.sh (see the README).", c.out.display());
            let failed = plan.checks.iter().filter(|k| !k.ok).count();
            if failed > 0 {
                return Err(format!("{failed} check(s) failed (see FAIL above); the file was written so you can look at it, but do not make this part"));
            }
        }
        Cmd::Spectral(c) => {
            let sensor = Sensor::parse(&c.sensor)?;
            let main_l = parse_lenses(&c.main)?;
            let main = Optics { sensor: sensor.clone(), lens: *main_l.first().ok_or("give the main lens")? };
            let lenses = parse_lenses(&c.lens)?;
            let lines = parse_list(&c.lines, "lines per mm")?;
            let mut rs = Vec::new();
            for (i, l) in lenses.iter().enumerate() {
                for &g in &lines {
                    if !(g.is_finite() && (10.0..=3000.0).contains(&g)) {
                        return Err("grating lines per mm must be between 10 and 3000".into());
                    }
                    rs.push(skyplan::spectral::evaluate(
                        &skyplan::spectral::SpectralCase { label: format!("{}{}", (b'a' + i as u8) as char, rs.len() % lines.len() + 1), optics: Optics { sensor: sensor.clone(), lens: *l }, lines_per_mm: g },
                        &main,
                    ));
                }
            }
            let md = skyplan::spectral::table_md(&rs, &main);
            print!("{md}");
            if let Some(o) = &c.out {
                write_file(o, &md)?;
                eprintln!("Wrote {}", o.display());
            }
        }
        Cmd::StlInfo(c) => {
            let i = skyplan::stl::read_file(&c.file)?;
            println!("File: {}", c.file.display());
            println!("Triangles: {}, vertices: {}", i.triangles, i.vertices);
            println!("Volume: {:.1} cm3", i.volume_mm3 / 1000.0);
            println!(
                "Size: {:.1} x {:.1} x {:.1} mm (x from {:.1} to {:.1}, y from {:.1} to {:.1}, z from {:.1} to {:.1})",
                i.bbox_hi[0] - i.bbox_lo[0],
                i.bbox_hi[1] - i.bbox_lo[1],
                i.bbox_hi[2] - i.bbox_lo[2],
                i.bbox_lo[0],
                i.bbox_hi[0],
                i.bbox_lo[1],
                i.bbox_hi[1],
                i.bbox_lo[2],
                i.bbox_hi[2]
            );
            println!("Separate pieces: {}", i.shells);
            println!("Edges not shared by exactly two faces: {}", i.bad_edges);
            if i.is_single_closed_solid() {
                println!("Result: ONE CLOSED SOLID");
            } else {
                return Err("the STL is not one closed solid (see the counts above)".into());
            }
        }
        Cmd::Chart(c) => {
            let l = c.lens.build()?;
            let site = c.site.site()?;
            let scene = Scene::new(site, Pointing::new(c.az, c.el)?, 100.0, c.site.min_elev)?;
            if !(c.sun_margin.is_finite() && (0.0..=30.0).contains(&c.sun_margin)) {
                return Err("--sun-margin must be between 0 and 30 degrees".into());
            }
            let title = format!(
                "{} {}: centre line azimuth {}, elevation {}",
                l.lens_summary(),
                l.arrangement.short(),
                fmt_num(scene.pointing.az_deg),
                fmt_num(scene.pointing.el_deg)
            );
            let svg = chart::chart_svg(&l, &scene, &chart::ChartOptions { title, show_sun: c.sun, lat_deg: site.lat_deg });
            write_file(&c.out, &svg)?;
            println!("Wrote {}", c.out.display());
            if c.sun {
                let views: Vec<_> = l.cameras.iter().map(|cam| cam.poly().map(|v| scene.pointing.unit_to_enu(v))).collect();
                println!();
                print!("{}", report::sun_text(&l, &views, site.lat_deg, c.sun_margin));
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("skyplan: {e}");
            ExitCode::from(2)
        }
    }
}
