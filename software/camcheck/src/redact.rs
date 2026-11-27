//! Keeping passwords out of everything camcheck prints or writes.
//!
//! Two layers:
//! 1. Credentials are taken out of the RTSP address before it is handed to the RTSP
//!    library, so the library never sees them inside a URL.
//! 2. Every message that leaves the program is passed through [`Redactor::clean`], which
//!    replaces any known password text and any `user:password@` part of an address.

use url::Url;

/// A camera address split into a password-free URL and the credentials.
#[derive(Clone)]
pub struct SplitUrl {
    /// The address with no user name or password in it.
    pub url: Url,
    pub username: Option<String>,
    pub password: Option<String>,
}

impl std::fmt::Debug for SplitUrl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SplitUrl")
            .field("url", &self.url.as_str())
            .field("username", &self.username)
            .field("password", &self.password.as_ref().map(|_| "<redacted>"))
            .finish()
    }
}

impl SplitUrl {
    /// The address as it may be shown to people: user name kept, password replaced.
    pub fn display(&self) -> String {
        let mut u = self.url.clone();
        if let Some(user) = &self.username {
            let _ = u.set_username(user);
            if self.password.is_some() {
                let _ = u.set_password(Some("REDACTED"));
            }
        }
        u.to_string()
    }
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(h), Some(l)) = (
                (bytes[i + 1] as char).to_digit(16),
                (bytes[i + 2] as char).to_digit(16),
            )
        {
            out.push((h * 16 + l) as u8);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Parse a camera address and separate any `user:password@` part from it.
///
/// The error text never contains the address itself, since a badly typed address may
/// still hold a password.
pub fn split_url(raw: &str) -> Result<SplitUrl, String> {
    let mut url = Url::parse(raw.trim()).map_err(|e| {
        format!("the camera address is not a valid address ({e}); it should look like rtsp://192.168.1.10:554/stream1")
    })?;
    match url.scheme() {
        "rtsp" => {}
        "rtsps" => {
            return Err("rtsps:// (encrypted RTSP) is not supported; use rtsp://".into());
        }
        other => {
            return Err(format!(
                "the camera address must start with rtsp:// (it starts with {other}://)"
            ));
        }
    }
    if url.host_str().is_none_or(|h| h.is_empty()) {
        return Err("the camera address has no host (IP address or name) in it".into());
    }
    let username = (!url.username().is_empty()).then(|| percent_decode(url.username()));
    let password = url.password().map(percent_decode);
    let _ = url.set_username("");
    let _ = url.set_password(None);
    Ok(SplitUrl {
        url,
        username,
        password,
    })
}

/// Removes passwords from text.
#[derive(Default, Clone)]
pub struct Redactor {
    secrets: Vec<String>,
}

impl Redactor {
    pub fn new() -> Self {
        Self::default()
    }

    /// Remember a password so that it is removed wherever it shows up.
    pub fn add_secret(&mut self, secret: &str) {
        if secret.is_empty() {
            return;
        }
        // Also catch the percent-encoded spelling, as it appears inside addresses.
        let encoded: String = url::form_urlencoded::byte_serialize(secret.as_bytes()).collect();
        for s in [secret.to_string(), encoded] {
            if !self.secrets.contains(&s) {
                self.secrets.push(s);
            }
        }
        // Longest first, so a password containing another is removed whole.
        self.secrets.sort_by_key(|s| std::cmp::Reverse(s.len()));
    }

    /// Return `text` with every known password, and any `scheme://user:pass@` part,
    /// replaced by REDACTED.
    pub fn clean(&self, text: &str) -> String {
        let mut out = strip_userinfo_passwords(text);
        for s in &self.secrets {
            out = out.replace(s.as_str(), "REDACTED");
        }
        out
    }
}

/// Replace the password in any `xxx://user:password@host` found in free text.
pub fn strip_userinfo_passwords(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(pos) = rest.find("://") {
        let (head, tail) = rest.split_at(pos + 3);
        out.push_str(head);
        // The authority part ends at the first '/', whitespace or quote.
        let end = tail
            .find(|c: char| c == '/' || c.is_whitespace() || c == '"' || c == '\'' || c == '>')
            .unwrap_or(tail.len());
        let authority = &tail[..end];
        if let Some(at) = authority.rfind('@') {
            let userinfo = &authority[..at];
            match userinfo.find(':') {
                Some(colon) => {
                    out.push_str(&userinfo[..colon]);
                    out.push_str(":REDACTED");
                }
                None => out.push_str(userinfo),
            }
            out.push_str(&authority[at..]);
        } else {
            out.push_str(authority);
        }
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_credentials_out() {
        let s = split_url("rtsp://admin:s3cr%40t@192.168.1.10:554/stream1?ch=1").unwrap();
        assert_eq!(s.url.as_str(), "rtsp://192.168.1.10:554/stream1?ch=1");
        assert_eq!(s.username.as_deref(), Some("admin"));
        assert_eq!(s.password.as_deref(), Some("s3cr@t"));
        assert_eq!(
            s.display(),
            "rtsp://admin:REDACTED@192.168.1.10:554/stream1?ch=1"
        );
        assert!(!format!("{s:?}").contains("s3cr"));
    }

    #[test]
    fn no_credentials() {
        let s = split_url("rtsp://cam.local/live").unwrap();
        assert!(s.username.is_none() && s.password.is_none());
        assert_eq!(s.display(), "rtsp://cam.local/live");
    }

    #[test]
    fn bad_addresses_give_plain_errors_without_the_address() {
        let e = split_url("http://admin:hunter2@x/").unwrap_err();
        assert!(e.contains("rtsp://"));
        assert!(!e.contains("hunter2"));
        let e = split_url("admin:hunter2 not a url").unwrap_err();
        assert!(!e.contains("hunter2"));
        assert!(split_url("rtsps://x/").is_err());
    }

    #[test]
    fn free_text_userinfo_is_stripped() {
        let t =
            "failed to connect to rtsp://u:pw@10.0.0.1:554/a and rtsp://plain/b, also 'x://a:b@c'";
        let c = strip_userinfo_passwords(t);
        assert_eq!(
            c,
            "failed to connect to rtsp://u:REDACTED@10.0.0.1:554/a and rtsp://plain/b, also 'x://a:REDACTED@c'"
        );
    }

    #[test]
    fn known_secrets_are_removed_anywhere() {
        let mut r = Redactor::new();
        r.add_secret("p@ss word");
        r.add_secret("");
        let c = r.clean("auth failed for password p@ss word (p%40ss+word)");
        assert!(!c.contains("p@ss"), "{c}");
        assert!(!c.contains("p%40ss"), "{c}");
    }
}
