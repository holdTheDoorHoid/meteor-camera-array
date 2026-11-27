//! SVG picture of the sky with each camera's view.
//!
//! Projection: the horizon is the outer circle and the zenith the centre;
//! distance from the centre is proportional to angle from the zenith. North
//! is at the top and east on the LEFT, as on a sky map held overhead.

use crate::earth::alt_az;
use crate::footprint::{cap_normals, Scene};
use crate::geom::{densify_ring, V3, DEG};
use crate::layout::Layout;
use crate::sun;

const W: f64 = 820.0;
const CX: f64 = 410.0;
const CY: f64 = 430.0;
const R: f64 = 340.0;
const COLOURS: [&str; 12] = [
    "#1f77b4", "#d62728", "#2ca02c", "#9467bd", "#e6850e", "#17becf", "#8c564b", "#e377c2", "#7f7f7f", "#bcbd22", "#393b79", "#637939",
];

fn proj(d: V3) -> (f64, f64) {
    let (alt, az) = alt_az(d);
    let r = (90.0 - alt) / 90.0 * R;
    (CX - r * (az * DEG).sin(), CY - r * (az * DEG).cos())
}

fn proj_alt_az(alt: f64, az: f64) -> (f64, f64) {
    let r = (90.0 - alt) / 90.0 * R;
    (CX - r * (az * DEG).sin(), CY - r * (az * DEG).cos())
}

fn esc(s: &str) -> String {
    crate::footprint::xml_escape(s)
}

pub struct ChartOptions {
    pub title: String,
    pub show_sun: bool,
    pub lat_deg: f64,
}

pub fn chart_svg(layout: &Layout, scene: &Scene, opts: &ChartOptions) -> String {
    let legend_lines = layout.cameras.len() + 6;
    let h = 2.0 * CY - 20.0 + 20.0 * legend_lines as f64;
    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{W}\" height=\"{h:.0}\" viewBox=\"0 0 {W} {h:.0}\" font-family=\"Helvetica, Arial, sans-serif\" font-size=\"13\">\n"
    ));
    s.push_str(&format!("<rect width=\"{W}\" height=\"{h:.0}\" fill=\"#ffffff\"/>\n"));
    s.push_str(&format!("<text x=\"{CX}\" y=\"28\" text-anchor=\"middle\" font-size=\"17\" font-weight=\"bold\">{}</text>\n", esc(&opts.title)));
    // Grid: altitude circles and azimuth spokes.
    for alt in [60.0, 30.0] {
        let r = (90.0 - alt) / 90.0 * R;
        s.push_str(&format!("<circle cx=\"{CX}\" cy=\"{CY}\" r=\"{r:.1}\" fill=\"none\" stroke=\"#cccccc\"/>\n"));
        let (x, y) = proj_alt_az(alt, 180.0);
        s.push_str(&format!("<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#999999\" font-size=\"11\">{alt:.0}\u{b0}</text>\n", x + 3.0, y - 3.0));
    }
    if scene.min_elev_deg > 0.0 {
        let r = (90.0 - scene.min_elev_deg) / 90.0 * R;
        s.push_str(&format!(
            "<circle cx=\"{CX}\" cy=\"{CY}\" r=\"{r:.1}\" fill=\"none\" stroke=\"#999999\" stroke-dasharray=\"4 4\"/>\n"
        ));
    }
    for k in 0..12 {
        let az = k as f64 * 30.0;
        let (x, y) = proj_alt_az(0.0, az);
        s.push_str(&format!("<line x1=\"{CX}\" y1=\"{CY}\" x2=\"{x:.1}\" y2=\"{y:.1}\" stroke=\"#eeeeee\"/>\n"));
    }
    s.push_str(&format!("<circle cx=\"{CX}\" cy=\"{CY}\" r=\"{R}\" fill=\"none\" stroke=\"#333333\" stroke-width=\"1.5\"/>\n"));
    for (label, az) in [("N", 0.0), ("E", 90.0), ("S", 180.0), ("W", 270.0)] {
        let r = R + 32.0;
        let (x, y) = (CX - r * (az * DEG).sin(), CY - r * (az * DEG).cos());
        s.push_str(&format!(
            "<text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"16\" font-weight=\"bold\">{label}</text>\n",
            y + 6.0
        ));
    }
    // Sun.
    if opts.show_sun {
        if let Some(((r0, r1), (s0, s1))) = sun::rise_set_ranges(opts.lat_deg) {
            for (a0, a1, label) in [(r0.min(r1), r0.max(r1), "sunrise directions over the year"), (s0.min(s1), s0.max(s1), "sunset directions over the year")] {
                let rr = R + 12.0;
                let mut d = String::new();
                let n = 60;
                for i in 0..=n {
                    let az = a0 + (a1 - a0) * i as f64 / n as f64;
                    let (x, y) = (CX - rr * (az * DEG).sin(), CY - rr * (az * DEG).cos());
                    d.push_str(&format!("{}{x:.1},{y:.1} ", if i == 0 { "M" } else { "L" }));
                }
                s.push_str(&format!("<path d=\"{d}\" fill=\"none\" stroke=\"#f2a900\" stroke-width=\"7\"><title>{label}</title></path>\n"));
            }
            for (decl, label) in [(sun::OBLIQUITY_DEG, "Sun's path, June solstice"), (0.0, "Sun's path, equinoxes"), (-sun::OBLIQUITY_DEG, "Sun's path, December solstice")] {
                let mut d = String::new();
                let mut pen = false;
                let mut label_at: Option<(f64, f64)> = None;
                for i in -720..=720 {
                    let ha = i as f64 * 0.25;
                    let v = sun::sun_enu(opts.lat_deg, decl, ha);
                    if v.z < 0.0 {
                        pen = false;
                        continue;
                    }
                    let (x, y) = proj(v);
                    d.push_str(&format!("{}{x:.1},{y:.1} ", if pen { "L" } else { "M" }));
                    pen = true;
                    if i == 0 {
                        label_at = Some((x, y));
                    }
                }
                s.push_str(&format!(
                    "<path d=\"{d}\" fill=\"none\" stroke=\"#f2a900\" stroke-width=\"1.5\" stroke-dasharray=\"6 4\"><title>{label}</title></path>\n"
                ));
                if let Some((x, y)) = label_at {
                    s.push_str(&format!("<text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"#a06f00\" font-size=\"11\">{}</text>\n", y - 5.0, esc(label)));
                }
            }
        }
    }
    // Camera views.
    let horizon = cap_normals(0.0);
    for (i, cam) in layout.cameras.iter().enumerate() {
        let col = COLOURS[i % COLOURS.len()];
        let poly = cam.poly().map(|v| scene.pointing.unit_to_enu(v)).clip(&horizon);
        if poly.is_empty() {
            continue;
        }
        let mut d = String::new();
        for (k, p) in densify_ring(&poly.verts, 0.5 * DEG).iter().enumerate() {
            let (x, y) = proj(*p);
            d.push_str(&format!("{}{x:.1},{y:.1} ", if k == 0 { "M" } else { "L" }));
        }
        d.push('Z');
        s.push_str(&format!("<path d=\"{d}\" fill=\"{col}\" fill-opacity=\"0.16\" stroke=\"{col}\" stroke-width=\"2\"/>\n"));
        let axis = scene.pointing.unit_to_enu(cam.axis());
        let at = if axis.z > 0.0 { axis } else { poly.centre() };
        let (x, y) = proj(at);
        s.push_str(&format!(
            "<text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"16\" font-weight=\"bold\" fill=\"{col}\">{}</text>\n",
            y + 6.0,
            esc(&cam.name)
        ));
    }
    let b = scene.pointing.unit_to_enu(V3::new(0.0, 1.0, 0.0));
    let (bx, by) = proj(b);
    s.push_str(&format!(
        "<path d=\"M{:.1},{by:.1} L{:.1},{by:.1} M{bx:.1},{:.1} L{bx:.1},{:.1}\" stroke=\"#000000\" stroke-width=\"2\"/>\n",
        bx - 8.0,
        bx + 8.0,
        by - 8.0,
        by + 8.0
    ));
    // Legend.
    let mut y = 2.0 * CY - 10.0;
    let mut line = |s: &mut String, text: &str, colour: &str| {
        s.push_str(&format!("<text x=\"30\" y=\"{y:.0}\" fill=\"{colour}\">{}</text>\n", esc(text)));
        y += 20.0;
    };
    line(
        &mut s,
        &format!(
            "Centre line (+): azimuth {:.1}\u{b0}, elevation {:.1}\u{b0}. Site {:.4}, {:.4}. Looking up: north at top, east at LEFT.",
            scene.pointing.az_deg, scene.pointing.el_deg, scene.site.lat_deg, scene.site.lon_deg
        ),
        "#000000",
    );
    for (i, cam) in layout.cameras.iter().enumerate() {
        let axis = scene.pointing.unit_to_enu(cam.axis());
        let (alt, az) = alt_az(axis);
        line(
            &mut s,
            &format!(
                "{}: {}, {:.1} x {:.1}\u{b0}, centre at azimuth {:.1}\u{b0}, elevation {:.1}\u{b0}",
                cam.name,
                cam.optics.lens.label(),
                cam.optics.fov_h_deg(),
                cam.optics.fov_v_deg(),
                az,
                alt
            ),
            COLOURS[i % COLOURS.len()],
        );
    }
    if scene.min_elev_deg > 0.0 {
        line(&mut s, &format!("Dashed grey circle: {:.0}\u{b0} elevation (lowest sky counted).", scene.min_elev_deg), "#555555");
    }
    if opts.show_sun {
        line(&mut s, "Orange bars outside the horizon: the spread of sunrise and sunset directions over a year.", "#a06f00");
        line(&mut s, "Dashed orange: the Sun's daily path at the solstices and equinoxes; the Sun is always between the outer two.", "#a06f00");
    }
    line(&mut s, "Ideal lenses (no distortion). Made by skyplan.", "#555555");
    s.push_str("</svg>\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::earth::{Pointing, Site};
    use crate::layout::{build, Arrangement, OverlapChoice};
    use crate::optics::{Lens, Sensor};

    #[test]
    fn chart_has_every_camera_and_is_valid_looking_svg() {
        let l = build(&Sensor::imx678(), &[Lens { focal_mm: 6.0, f_number: Some(1.7) }], &Arrangement::Grid { rows: 2, cols: 2 }, OverlapChoice::Auto).unwrap();
        let sc = Scene::new(Site::new(39.95, -75.16).unwrap(), Pointing::new(90.0, 50.0).unwrap(), 100.0, 15.0).unwrap();
        let svg = chart_svg(&l, &sc, &ChartOptions { title: "Test <&>".into(), show_sun: true, lat_deg: 39.95 });
        assert!(svg.starts_with("<svg") && svg.trim_end().ends_with("</svg>"));
        for c in ["C1", "C2", "C3", "C4"] {
            assert!(svg.contains(&format!(">{c}</text>")));
        }
        assert!(svg.contains("Test &lt;&amp;&gt;"));
        assert!(!svg.contains("NaN"));
        assert!(svg.contains("sunrise directions"));
    }

    #[test]
    fn projection_puts_east_on_the_left() {
        let (x, _) = proj_alt_az(0.0, 90.0);
        assert!(x < CX);
        let (_, y) = proj_alt_az(0.0, 0.0);
        assert!(y < CY);
        let (x, y) = proj_alt_az(90.0, 123.0);
        assert!((x - CX).abs() < 1e-9 && (y - CY).abs() < 1e-9);
    }
}
