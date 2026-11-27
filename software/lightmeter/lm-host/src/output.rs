//! Writes records into one JSON Lines file per UTC hour:
//! `<dir>/lm-YYYY-MM-DDTHH.jsonl`. Files are opened for appending, so a
//! restarted logger continues the hour's file.

use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use crate::record::Record;

pub struct HourlyWriter {
    dir: PathBuf,
    /// Up to two open files: records near an hour boundary can arrive a
    /// little out of order.
    open: Vec<(i64, BufWriter<File>)>,
    pub lines_written: u64,
}

impl HourlyWriter {
    pub fn new(dir: &Path) -> Result<HourlyWriter, String> {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("cannot create the output folder {}: {e}", dir.display()))?;
        Ok(HourlyWriter { dir: dir.to_path_buf(), open: Vec::new(), lines_written: 0 })
    }

    pub fn file_name_for(rec: &Record) -> String {
        format!("lm-{}.jsonl", rec.time().hour_name())
    }

    pub fn write(&mut self, rec: &Record) -> Result<(), String> {
        let hour = rec.time().sec.div_euclid(3600);
        let pos = match self.open.iter().position(|(h, _)| *h == hour) {
            Some(p) => p,
            None => {
                let path = self.dir.join(Self::file_name_for(rec));
                let f = OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&path)
                    .map_err(|e| format!("cannot open {} for writing: {e}", path.display()))?;
                if self.open.len() >= 2 {
                    // close the oldest hour
                    let oldest = (0..self.open.len()).min_by_key(|&i| self.open[i].0).unwrap_or(0);
                    let (_, mut w) = self.open.remove(oldest);
                    w.flush().map_err(|e| format!("cannot finish writing a file: {e}"))?;
                }
                self.open.push((hour, BufWriter::new(f)));
                self.open.len() - 1
            }
        };
        let w = &mut self.open[pos].1;
        let line = rec.to_json();
        w.write_all(line.as_bytes())
            .and_then(|_| w.write_all(b"\n"))
            .map_err(|e| format!("cannot write to the output file (disk full?): {e}"))?;
        self.lines_written += 1;
        Ok(())
    }

    pub fn flush(&mut self) -> Result<(), String> {
        for (_, w) in self.open.iter_mut() {
            w.flush().map_err(|e| format!("cannot write to the output file (disk full?): {e}"))?;
        }
        Ok(())
    }
}

impl Drop for HourlyWriter {
    fn drop(&mut self) {
        let _ = self.flush();
    }
}
