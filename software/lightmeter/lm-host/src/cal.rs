//! Calibration file: how to turn the converter's raw counts into
//! photocurrent and, optionally, illuminance and magnitude.
//!
//! The file is plain text, one `name = value` per line, `#` starts a comment:
//!
//! ```text
//! vref_volts = 2.5
//! slope_volts_per_decade = 0.200
//! volts_at_reference = 1.500
//! reference_amps = 1e-6
//! dark_amps = 0
//! lux_per_amp = 1.05e6        # optional
//! zero_magnitude_lux = 2.54e-6 # optional
//! ```

use std::path::Path;

#[derive(Clone, Debug, PartialEq)]
pub struct Calibration {
    /// Converter reference voltage; full scale is ±2 × vref at gain 1.
    pub vref_volts: f64,
    /// Log amplifier slope (ADL5304: about 0.200 V per decade).
    pub slope_volts_per_decade: f64,
    /// Output voltage at `reference_amps`.
    pub volts_at_reference: f64,
    pub reference_amps: f64,
    /// Current to subtract (photodiode dark current), amperes.
    pub dark_amps: f64,
    /// Lux at the diode per ampere of photocurrent (None = do not convert).
    pub lux_per_amp: Option<f64>,
    /// Lux from a magnitude-0 source (2.54e-6 above the atmosphere).
    pub zero_magnitude_lux: Option<f64>,
}

impl Default for Calibration {
    /// Matches the simulator; NOT a measured calibration.
    fn default() -> Self {
        Calibration {
            vref_volts: 2.5,
            slope_volts_per_decade: 0.2,
            volts_at_reference: 1.5,
            reference_amps: 1e-6,
            dark_amps: 0.0,
            lux_per_amp: None,
            zero_magnitude_lux: None,
        }
    }
}

impl Calibration {
    pub fn parse(text: &str) -> Result<Calibration, String> {
        let mut c = Calibration::default();
        let mut seen = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                return Err(format!("line {}: expected \"name = value\", found \"{line}\"", n + 1));
            };
            let k = k.trim();
            const KNOWN: [&str; 7] = [
                "vref_volts",
                "slope_volts_per_decade",
                "volts_at_reference",
                "reference_amps",
                "dark_amps",
                "lux_per_amp",
                "zero_magnitude_lux",
            ];
            if !KNOWN.contains(&k) {
                return Err(format!("line {}: unknown setting \"{k}\". Known settings: {}", n + 1, KNOWN.join(", ")));
            }
            let v: f64 = v.trim().trim_matches('"').parse().map_err(|_| {
                format!("line {}: the value for {k} is not a number: \"{}\"", n + 1, v.trim())
            })?;
            if !v.is_finite() {
                return Err(format!("line {}: the value for {k} must be a finite number", n + 1));
            }
            match k {
                "vref_volts" => c.vref_volts = v,
                "slope_volts_per_decade" => c.slope_volts_per_decade = v,
                "volts_at_reference" => c.volts_at_reference = v,
                "reference_amps" => c.reference_amps = v,
                "dark_amps" => c.dark_amps = v,
                "lux_per_amp" => c.lux_per_amp = Some(v),
                "zero_magnitude_lux" => c.zero_magnitude_lux = Some(v),
                _ => {}
            }
            seen.push(k.to_string());
        }
        if c.vref_volts <= 0.0 || c.slope_volts_per_decade == 0.0 || c.reference_amps <= 0.0 {
            return Err("vref_volts and reference_amps must be above zero and slope_volts_per_decade must not be zero".into());
        }
        if c.zero_magnitude_lux.is_some_and(|z| z <= 0.0) || c.lux_per_amp.is_some_and(|z| z <= 0.0) {
            return Err("lux_per_amp and zero_magnitude_lux must be above zero".into());
        }
        Ok(c)
    }

    pub fn load(path: &Path) -> Result<Calibration, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read the calibration file {}: {e}", path.display()))?;
        Calibration::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn volts(&self, raw: i32) -> f64 {
        lm_proto::ads1256::count_to_volts(raw, self.vref_volts)
    }

    /// Photocurrent in amperes (linear units, dark current removed).
    pub fn amps(&self, raw: i32) -> f64 {
        let v = self.volts(raw);
        self.reference_amps * 10f64.powf((v - self.volts_at_reference) / self.slope_volts_per_decade) - self.dark_amps
    }

    pub fn lux(&self, amps: f64) -> Option<f64> {
        self.lux_per_amp.map(|k| amps * k)
    }

    /// Apparent magnitude of a light that adds `amps` to the diode.
    pub fn magnitude(&self, amps: f64) -> Option<f64> {
        let lux = self.lux(amps)?;
        let z = self.zero_magnitude_lux?;
        if lux > 0.0 {
            Some(-2.5 * (lux / z).log10())
        } else {
            None
        }
    }

    /// An example file, matching the simulator's amplifier model.
    pub fn example_text() -> &'static str {
        "# Light meter calibration. EXAMPLE ONLY: these numbers match the simulator,\n\
         # not a real unit. Replace them with the bench results (head-electronics.md 6.9).\n\
         vref_volts = 2.5                 # converter reference\n\
         slope_volts_per_decade = 0.200   # log amplifier slope\n\
         volts_at_reference = 1.500       # amplifier output at reference_amps\n\
         reference_amps = 1e-6\n\
         dark_amps = 0                    # photodiode dark current to subtract\n\
         lux_per_amp = 1.05e6             # about 1 / (0.95 uA per lux), S1337 with tungsten light\n\
         zero_magnitude_lux = 2.54e-6     # a magnitude-0 star above the atmosphere\n"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_parses_and_inverts_the_log_law() {
        let c = Calibration::parse(Calibration::example_text()).unwrap();
        // 1 µA gives 1.5 V; 1.5 V is 1.5/5 of full scale
        let raw = (1.5 / 5.0 * 8_388_607.0f64).round() as i32;
        assert!((c.amps(raw) / 1e-6 - 1.0).abs() < 1e-5);
        let raw = ((1.5 - 0.6) / 5.0 * 8_388_607.0f64).round() as i32; // three decades down
        assert!((c.amps(raw) / 1e-9 - 1.0).abs() < 1e-4);
        // a magnitude 0 source gives 2.54e-6 lux
        let m = c.magnitude(2.54e-6 / 1.05e6).unwrap();
        assert!(m.abs() < 1e-9);
    }

    #[test]
    fn errors_are_plain() {
        assert!(Calibration::parse("vref_volts 2.5").unwrap_err().contains("line 1"));
        assert!(Calibration::parse("vref = 2.5").unwrap_err().contains("unknown setting"));
        assert!(Calibration::parse("vref_volts = two").unwrap_err().contains("not a number"));
        assert!(Calibration::parse("vref_volts = 0").is_err());
        assert!(Calibration::parse("# only a comment\n\n").is_ok());
    }
}
