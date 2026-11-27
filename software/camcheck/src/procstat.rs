//! This program's own processor and memory use during a run: a first look at the load
//! that receiving several 4K streams puts on the indoor computer (spec test T5).
//!
//! Note that camcheck does not decode pictures, so a program that does (GMN's RMS) will
//! use a great deal more processor time than shown here.

use std::time::{Duration, Instant};

use serde::Serialize;

/// Processor time used by this process so far (user + system), in seconds.
#[cfg(unix)]
pub fn cpu_seconds() -> Option<f64> {
    // SAFETY: getrusage only writes into the struct we pass.
    unsafe {
        let mut ru: libc::rusage = std::mem::zeroed();
        if libc::getrusage(libc::RUSAGE_SELF, &mut ru) != 0 {
            return None;
        }
        let t = |tv: libc::timeval| tv.tv_sec as f64 + tv.tv_usec as f64 / 1e6;
        Some(t(ru.ru_utime) + t(ru.ru_stime))
    }
}

#[cfg(not(unix))]
pub fn cpu_seconds() -> Option<f64> {
    None
}

/// Memory currently held in RAM by this process, in megabytes (Linux only).
pub fn resident_mb() -> Option<f64> {
    let text = std::fs::read_to_string("/proc/self/status").ok()?;
    parse_status_kb(&text, "VmRSS:").map(|kb| kb / 1024.0)
}

/// Read a "Name:   1234 kB" line from /proc/self/status.
pub fn parse_status_kb(text: &str, key: &str) -> Option<f64> {
    text.lines()
        .find(|l| l.starts_with(key))?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProcessLoad {
    /// Processor use averaged over the run. 100 means one processor core fully busy.
    pub cpu_percent_mean: Option<f64>,
    /// Highest one-second processor use.
    pub cpu_percent_peak: Option<f64>,
    /// Highest memory held in RAM, megabytes.
    pub memory_mb_peak: Option<f64>,
    /// Processor cores this computer reports.
    pub cores: usize,
    pub samples: usize,
}

/// Collects one-second samples of processor and memory use.
pub struct Sampler {
    start_wall: Instant,
    start_cpu: Option<f64>,
    last: (Instant, Option<f64>),
    peak_cpu: Option<f64>,
    peak_mem: Option<f64>,
    samples: usize,
}

impl Default for Sampler {
    fn default() -> Self {
        Self::new()
    }
}

impl Sampler {
    pub fn new() -> Self {
        let now = Instant::now();
        let cpu = cpu_seconds();
        Sampler {
            start_wall: now,
            start_cpu: cpu,
            last: (now, cpu),
            peak_cpu: None,
            peak_mem: resident_mb(),
            samples: 0,
        }
    }

    /// Take a sample now. Call about once a second.
    pub fn sample(&mut self) {
        let now = Instant::now();
        let cpu = cpu_seconds();
        let dt = now.duration_since(self.last.0);
        if dt >= Duration::from_millis(200)
            && let (Some(c1), Some(c0)) = (cpu, self.last.1)
        {
            let pct = (c1 - c0) / dt.as_secs_f64() * 100.0;
            self.peak_cpu = Some(self.peak_cpu.map_or(pct, |p: f64| p.max(pct)));
            self.samples += 1;
            self.last = (now, cpu);
        }
        if let Some(m) = resident_mb() {
            self.peak_mem = Some(self.peak_mem.map_or(m, |p: f64| p.max(m)));
        }
    }

    pub fn finish(mut self) -> ProcessLoad {
        self.sample();
        let wall = self.start_wall.elapsed().as_secs_f64();
        let mean = match (cpu_seconds(), self.start_cpu) {
            (Some(c1), Some(c0)) if wall > 0.0 => Some((c1 - c0) / wall * 100.0),
            _ => None,
        };
        ProcessLoad {
            cpu_percent_mean: mean,
            cpu_percent_peak: self.peak_cpu,
            memory_mb_peak: self.peak_mem,
            cores: std::thread::available_parallelism().map_or(1, |n| n.get()),
            samples: self.samples,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_status_line() {
        let t = "Name:\tcamcheck\nVmHWM:\t   20480 kB\nVmRSS:\t   10240 kB\n";
        assert_eq!(parse_status_kb(t, "VmRSS:"), Some(10240.0));
        assert_eq!(parse_status_kb(t, "VmSwap:"), None);
    }

    #[test]
    fn sampler_reports_something_sane() {
        let mut s = Sampler::new();
        // Burn a little processor time.
        let mut x = 0u64;
        let t = Instant::now();
        while t.elapsed() < Duration::from_millis(250) {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
        }
        std::hint::black_box(x);
        s.sample();
        let load = s.finish();
        assert!(load.cores >= 1);
        if cfg!(target_os = "linux") {
            assert!(load.memory_mb_peak.unwrap() > 0.0);
            let m = load.cpu_percent_mean.unwrap();
            assert!(m > 10.0, "cpu mean {m}");
        }
    }
}
