//! stationkit: everything needed to bring up a multi-camera meteor station on
//! day one, generated from one site file.

pub mod checklist;
pub mod example;
pub mod geom;
pub mod mask;
pub mod resources;
pub mod rmsconf;
pub mod site;
pub mod stamps;
pub mod sun;
pub mod timesvc;
pub mod tools;

use std::path::{Path, PathBuf};

/// One generated file: path relative to the output folder, and its bytes.
pub struct OutFile {
    pub path: PathBuf,
    pub bytes: Vec<u8>,
}

fn text(path: &str, s: String) -> OutFile {
    OutFile { path: PathBuf::from(path), bytes: s.into_bytes() }
}

/// Everything `build` writes, in memory (so tests can look at it without a disk).
pub fn generate(s: &site::Site, site_file: &str) -> Vec<OutFile> {
    let mut out = Vec::new();
    out.push(text("README.md", index(s, site_file)));
    out.push(text("day-one-checklist.md", checklist::markdown(s, site_file)));
    out.push(text("cameras.txt", tools::cameras_txt(s, site_file)));
    out.push(text("commands.md", tools::commands_md(s)));
    out.push(text("resources.md", resources::markdown(s)));
    out.push(text("darkness.csv", resources::darkness_csv(s)));
    out.push(text("time/hub/config.txt.add", timesvc::hub_config_txt(s)));
    out.push(text("time/hub/gpsd", timesvc::hub_gpsd(s)));
    out.push(text("time/hub/chrony.conf", timesvc::hub_chrony(s)));
    out.push(text("time/base/chrony.conf", timesvc::base_chrony(s)));
    out.push(text("time/test-procedure.md", timesvc::test_procedure(s)));
    for (k, c) in s.rms_cameras().into_iter().enumerate() {
        let dir = format!("rms/{}", c.name);
        out.push(text(&format!("{dir}/settings.config"), rmsconf::fragment(s, c, k)));
        out.push(text(&format!("{dir}/checklist.md"), rmsconf::checklist(s, c)));
        let m = mask::camera_mask(c, s.sensor.width_px, s.sensor.height_px);
        out.push(OutFile { path: PathBuf::from(format!("{dir}/mask.bmp")), bytes: m.to_bmp() });
    }
    out
}

fn index(s: &site::Site, site_file: &str) -> String {
    let mut o = format!("# Station kit: {}\n\nWritten by stationkit from `{}`. **Nothing here has been tried on real hardware.** Start with `day-one-checklist.md`.\n\n", s.site.name, site_file);
    o += "| File | What it is |\n|---|---|\n";
    o += "| `day-one-checklist.md` | The steps, in order, from one camera on the bench to all cameras overnight. |\n";
    o += "| `rms/<camera>/settings.config` | The RMS settings to change in that station's `.config`, each line with its reason. |\n";
    o += "| `rms/<camera>/mask.bmp` | The RMS mask (timing light and other areas black). Copy into the station folder. |\n";
    o += "| `rms/<camera>/checklist.md` | The short list for that camera, including how to update the timing correction. |\n";
    o += "| `cameras.txt` | Camera list for `camcheck --cameras` (no passwords). |\n";
    o += "| `commands.md` | Ready-to-paste `camcheck` and `timelight` commands. |\n";
    o += "| `time/` | gpsd and chrony settings for HUB and BASE, and how to test them. |\n";
    o += "| `resources.md`, `darkness.csv` | Memory, files, drive size and drive wear for BASE; hours of darkness through the year. |\n\n";
    o += "## Cameras\n\n| Camera | Address | Station | RMS | Points at (az, el) |\n|---|---|---|---|---|\n";
    for c in &s.cameras {
        let (az, el) = geom::camera_pointing(s.pointing.azimuth_deg, s.pointing.elevation_deg, c.offset_right_deg, c.offset_up_deg);
        o += &format!("| {} | {} | {}{} | {} | {:.1}, {:.1} |\n", c.name, c.address, c.station_code, if c.station_is_placeholder() { " (placeholder)" } else { "" }, if c.run_rms { "yes" } else { "no" }, az, el);
    }
    let f = site::validate(s);
    if !f.warnings.is_empty() {
        o += "\n## Still to settle (warnings from the site file)\n\n";
        for w in &f.warnings {
            o += &format!("- {w}\n");
        }
    }
    o
}

/// Write the generated files under `dir`. Refuses to write into a folder that
/// has other files in it, unless it was made by stationkit before.
pub fn write_all(dir: &Path, files: &[OutFile]) -> Result<(), String> {
    if dir.exists() {
        let marker = dir.join("README.md");
        let empty = std::fs::read_dir(dir).map(|mut r| r.next().is_none()).unwrap_or(false);
        let ours = std::fs::read_to_string(&marker).map(|t| t.contains("Written by stationkit")).unwrap_or(false);
        if !empty && !ours {
            return Err(format!(
                "{} already exists and was not made by stationkit. Choose a new folder with --out, so nothing of yours is overwritten.",
                dir.display()
            ));
        }
    }
    for f in files {
        let p = dir.join(&f.path);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("cannot create folder {}: {e}", parent.display()))?;
        }
        std::fs::write(&p, &f.bytes).map_err(|e| format!("cannot write {}: {e}", p.display()))?;
    }
    Ok(())
}
