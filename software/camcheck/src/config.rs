//! The list of cameras to test: from `--url` options and/or a small camera list file.
//!
//! Camera list file format (one camera per line):
//!
//! ```text
//! # Lines starting with # are notes and are ignored.
//! C1 = rtsp://admin:password@192.168.1.11:554/stream1
//! C2 = "rtsp://192.168.1.12:554/stream1"
//! ```

use crate::redact::{SplitUrl, split_url};

#[derive(Debug, Clone)]
pub struct Camera {
    /// Short name, normally C1 to C5 (see docs/interfaces.md section 1).
    pub name: String,
    pub address: SplitUrl,
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 16
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Split `NAME=rtsp://...` into name and address; plain `rtsp://...` gives no name.
fn split_named(arg: &str) -> (Option<&str>, &str) {
    if let Some(eq) = arg.find('=') {
        let (name, rest) = (arg[..eq].trim(), arg[eq + 1..].trim());
        if valid_name(name) && !name.contains("://") && rest.contains("://") {
            return (Some(name), rest);
        }
    }
    (None, arg.trim())
}

fn unquote(s: &str) -> &str {
    let s = s.trim();
    if s.len() >= 2
        && ((s.starts_with('"') && s.ends_with('"')) || (s.starts_with('\'') && s.ends_with('\'')))
    {
        &s[1..s.len() - 1]
    } else {
        s
    }
}

/// Parse the text of a camera list file. `source` names the file in error messages.
pub fn parse_camera_file(text: &str, source: &str) -> Result<Vec<(String, String)>, String> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        let Some(eq) = line.find('=') else {
            return Err(format!(
                "{source}, line {}: expected `NAME = rtsp://address`, for example `C1 = rtsp://192.168.1.11/stream1`",
                i + 1
            ));
        };
        let name = unquote(&line[..eq]).to_string();
        let addr = unquote(&line[eq + 1..]).to_string();
        if !valid_name(&name) {
            return Err(format!(
                "{source}, line {}: camera name {name:?} should be short and use only letters, digits, - or _ (for example C1)",
                i + 1
            ));
        }
        if addr.is_empty() {
            return Err(format!(
                "{source}, line {}: camera {name} has no address",
                i + 1
            ));
        }
        out.push((name, addr));
    }
    Ok(out)
}

/// Build the final camera list from the file entries and the `--url` options.
/// Unnamed `--url` cameras are called cam1, cam2, ... in the order given.
pub fn build_camera_list(
    file_entries: Vec<(String, String)>,
    url_args: &[String],
) -> Result<Vec<Camera>, String> {
    let mut named: Vec<(String, String)> = file_entries;
    let mut unnamed = 0;
    for arg in url_args {
        let (name, addr) = split_named(arg);
        let name = match name {
            Some(n) => n.to_string(),
            None => {
                unnamed += 1;
                format!("cam{unnamed}")
            }
        };
        named.push((name, addr.to_string()));
    }
    if named.is_empty() {
        return Err(
            "no camera given. Use --url rtsp://... (repeat it for several cameras) or --cameras FILE"
                .into(),
        );
    }
    let mut cams: Vec<Camera> = Vec::new();
    for (name, addr) in named {
        if cams.iter().any(|c| c.name == name) {
            return Err(format!("camera name {name} is used twice"));
        }
        let address = split_url(&addr).map_err(|e| format!("camera {name}: {e}"))?;
        cams.push(Camera { name, address });
    }
    Ok(cams)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_file() {
        let text = "# bench\n\nC1 = rtsp://a:b@10.0.0.1/s\n C2=\"rtsp://10.0.0.2/s\"\n[cameras]\n";
        let e = parse_camera_file(text, "cams.txt").unwrap();
        assert_eq!(e.len(), 2);
        assert_eq!(e[1], ("C2".to_string(), "rtsp://10.0.0.2/s".to_string()));
    }

    #[test]
    fn file_errors_are_plain_and_have_line_numbers() {
        let e = parse_camera_file("C1 rtsp://x/", "cams.txt").unwrap_err();
        assert!(e.contains("line 1"), "{e}");
        let e = parse_camera_file("\nC 1 = rtsp://x/", "cams.txt").unwrap_err();
        assert!(e.contains("line 2"), "{e}");
        let e = parse_camera_file("C1 =", "cams.txt").unwrap_err();
        assert!(e.contains("no address"), "{e}");
    }

    #[test]
    fn builds_list_with_names() {
        let cams = build_camera_list(
            vec![("C1".into(), "rtsp://10.0.0.1/s".into())],
            &[
                "C2=rtsp://u:p@10.0.0.2/s".into(),
                "rtsp://10.0.0.3/s".into(),
                "rtsp://10.0.0.4/s?a=b".into(),
            ],
        )
        .unwrap();
        let names: Vec<_> = cams.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["C1", "C2", "cam1", "cam2"]);
        assert_eq!(cams[1].address.password.as_deref(), Some("p"));
        assert_eq!(cams[3].address.url.as_str(), "rtsp://10.0.0.4/s?a=b");
    }

    #[test]
    fn list_errors() {
        assert!(build_camera_list(vec![], &[]).is_err());
        let e =
            build_camera_list(vec![], &["C1=rtsp://a/".into(), "C1=rtsp://b/".into()]).unwrap_err();
        assert!(e.contains("twice"));
        let e = build_camera_list(vec![], &["C1=http://u:secret@a/".into()]).unwrap_err();
        assert!(e.starts_with("camera C1"));
        assert!(!e.contains("secret"));
    }
}
