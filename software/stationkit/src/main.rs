use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;

use stationkit::{example, generate, site, stamps, write_all};

#[derive(Parser)]
#[command(
    name = "stationkit",
    version,
    about = "Prepare everything needed to bring up the meteor station on day one, from one site file.",
    long_about = "Prepare everything needed to bring up the meteor station on day one, from one site file.

You describe the station once in a site file (where it is, where it points, each camera's
address, its timing-light glow and the parts of its picture to ignore). stationkit then writes
a folder with: the settings to change in GMN's station software (RMS) for each camera, each
camera's mask picture, the camera list and commands for camcheck and timelight, the GPS time
settings for HUB and BASE with a test procedure, an estimate of BASE's memory and disk, and a
step-by-step day-one checklist.

Start here:
  stationkit example --out site.toml       write a filled-in example to edit
  stationkit check site.toml               look for mistakes, explained plainly
  stationkit build site.toml --out kit     write the whole kit into the folder 'kit'

stationkit never touches a camera, HUB, BASE or the network, never changes RMS's own files,
and never writes a password anywhere (generated files carry the placeholder CAMERA_PASSWORD).",
    after_help = "Exit status: 0 = done, 1 = the site file has problems, 2 = the command could not run."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Write a filled-in example site file (first unit, near Philadelphia) to edit.
    Example {
        /// Where to write it. Without this it is shown on the screen. An existing file is never overwritten.
        #[arg(long, short, value_name = "FILE")]
        out: Option<PathBuf>,
    },
    /// Check a site file and explain any problems in plain words.
    #[command(long_about = "Check a site file and explain any problems in plain words.

Errors are mistakes that must be fixed before 'build' will run (for example an address that is
not an address, or a rectangle outside the picture). Warnings are things that are allowed but
still placeholders or risky (for example a pulse length that was never measured).")]
    Check {
        /// The site file (TOML), for example site.toml.
        site: PathBuf,
    },
    /// Write the whole day-one kit into a folder.
    #[command(long_about = "Write the whole day-one kit into a folder.

The site file is checked first; if it has errors nothing is written. The folder must be new,
empty, or one stationkit made before (it is then refreshed). Open README.md in the folder for
what each file is, and day-one-checklist.md for what to do.")]
    Build {
        /// The site file (TOML).
        site: PathBuf,
        /// The folder to write into, for example station-kit.
        #[arg(long, short, value_name = "FOLDER")]
        out: PathBuf,
    },
    /// Make timelight's timestamp list for one raw RMS video, from RMS's frame-time (FT) files.
    #[command(long_about = "Make timelight's timestamp list for one raw RMS video, from RMS's frame-time (FT) files.

Each frame of the video gets the time RMS gave it: the time in the video's file name plus the
frame's time inside the video, matched to RMS's FT entry within half a frame (the way RMS's own
FrameTimes.py does it). The result is the stamps.csv that 'timelight extract --timestamps' reads.

Get the frame times inside the video first (needs ffprobe):
  ffprobe -v error -select_streams v:0 -show_entries frame=pts_time -of csv=p=0 VIDEO.mkv > pts.txt")]
    Stamps {
        /// The raw video file (its name carries its start time), e.g. XX0001_20261127_031415_926000_video.mkv
        #[arg(long, value_name = "VIDEO")]
        video: String,
        /// Frame times inside the video, one per line, from ffprobe (see above).
        #[arg(long, value_name = "FILE")]
        pts: PathBuf,
        /// The station's TimeFiles folder (searched with its sub-folders), e.g. ~/RMS_data/XX0001/TimeFiles
        #[arg(long, value_name = "FOLDER")]
        times: PathBuf,
        /// Frames per second (25).
        #[arg(long, default_value_t = 25.0)]
        fps: f64,
        /// Where to write the list. Without this it is shown on the screen.
        #[arg(long, short, value_name = "FILE")]
        out: Option<PathBuf>,
    },
}

fn load(path: &PathBuf) -> Result<(site::Site, String), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read the site file {}: {e}", path.display()))?;
    let name = path.display().to_string();
    let s = site::parse(&text, &name)?;
    Ok((s, name))
}

fn print_findings(f: &site::Findings) {
    if f.errors.is_empty() {
        println!("No errors.");
    } else {
        println!("{} error(s) — must be fixed:", f.errors.len());
        for e in &f.errors {
            println!("  - {e}");
        }
    }
    if !f.warnings.is_empty() {
        println!("{} warning(s) — allowed, but still to settle:", f.warnings.len());
        for w in &f.warnings {
            println!("  - {w}");
        }
    }
}

fn run() -> Result<ExitCode, String> {
    let cli = Cli::parse();
    match cli.command {
        Command::Example { out } => match out {
            None => {
                print!("{}", example::EXAMPLE);
                Ok(ExitCode::SUCCESS)
            }
            Some(p) => {
                if p.exists() {
                    return Err(format!("{} already exists; choose another name (nothing was overwritten).", p.display()));
                }
                std::fs::write(&p, example::EXAMPLE).map_err(|e| format!("cannot write {}: {e}", p.display()))?;
                println!("Wrote {}. Edit it, then: stationkit check {}", p.display(), p.display());
                Ok(ExitCode::SUCCESS)
            }
        },
        Command::Check { site } => {
            let (s, _) = match load(&site) {
                Ok(v) => v,
                Err(e) => {
                    println!("{e}");
                    return Ok(ExitCode::from(1));
                }
            };
            let f = site::validate(&s);
            print_findings(&f);
            Ok(if f.errors.is_empty() { ExitCode::SUCCESS } else { ExitCode::from(1) })
        }
        Command::Build { site, out } => {
            let (s, name) = match load(&site) {
                Ok(v) => v,
                Err(e) => {
                    println!("{e}");
                    return Ok(ExitCode::from(1));
                }
            };
            let f = site::validate(&s);
            if !f.errors.is_empty() {
                print_findings(&f);
                println!("Nothing was written. Fix the errors and run build again.");
                return Ok(ExitCode::from(1));
            }
            let files = generate(&s, &name);
            write_all(&out, &files)?;
            println!("Wrote {} files into {}. Start with {}/day-one-checklist.md", files.len(), out.display(), out.display());
            if !f.warnings.is_empty() {
                println!("{} warning(s) still to settle (also listed in {}/README.md):", f.warnings.len(), out.display());
                for w in &f.warnings {
                    println!("  - {w}");
                }
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Stamps { video, pts, times, fps, out } => {
            let r = stamps::run(&video, &pts, &times, fps)?;
            match &out {
                Some(p) => std::fs::write(p, &r.csv).map_err(|e| format!("cannot write {}: {e}", p.display()))?,
                None => print!("{}", r.csv),
            }
            eprintln!(
                "{} frames: {} matched to RMS's frame times, {} not matched (kept the video's own time, snapped=0).",
                r.frames, r.snapped, r.not_snapped
            );
            if r.not_snapped > 0 {
                eprintln!("Unmatched frames are frames RMS dropped in processing, or a different station's TimeFiles folder.");
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("stationkit: {e}");
            ExitCode::from(2)
        }
    }
}
