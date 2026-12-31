//! The editor keeps the protocol separate from the endpoint. Only the
//! validated, complete URL crosses the existing server boundary.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Protocol {
    Direct,
    Socks5,
    Http,
    Https,
}
impl Protocol {
    pub const OPTIONS: [Self; 4] = [Self::Direct, Self::Socks5, Self::Http, Self::Https];

    pub fn label(self) -> &'static str {
        match self {
            Self::Direct => l::direct(),
            Self::Socks5 => "SOCKS5",
            Self::Http => "HTTP",
            Self::Https => "HTTPS",
        }
    }
    pub fn split(value: &str) -> Option<(Self, &str)> {
        let (scheme, endpoint) = value.split_once("://")?;
        let kind = match scheme.to_ascii_lowercase().as_str() {
            "http" => Self::Http,
            "https" => Self::Https,
            "socks5" | "socks5h" => Self::Socks5,
            _ => return None,
        };
        Some((kind, endpoint))
    }
    pub fn from_profile(p: &Profile) -> (Self, &str) {
        Self::split(&p.proxy).unwrap_or_else(|| {
            let default = if p.proxy_pending || !p.proxy.is_empty() {
                Self::Socks5
            } else {
                Self::Direct
            };
            (default, &p.proxy)
        })
    }
    pub fn url(self, endpoint: &str, original: &str) -> Result<String, &'static str> {
        if self == Self::Direct {
            return Ok(String::new());
        }
        let endpoint = endpoint.trim();
        if endpoint.is_empty() {
            return Err(l::proxy_required());
        }
        if endpoint.contains("://") {
            return Err(l::proxy_invalid());
        }
        if Self::split(original) == Some((self, endpoint)) {
            return Ok(original.to_owned());
        }
        Ok(format!(
            "{}://{}",
            self.label().to_ascii_lowercase(),
            endpoint
        ))
    }
}

pub struct Menu {
    pub opened: Instant,
    pub selected: usize,
}
impl Editor {
    pub fn menu_open(&self) -> bool {
        self.menu.is_some()
    }
    pub fn choose_protocol(&mut self, kind: Protocol, w: &mut Window, cx: &mut Cx) {
        self.menu = None;
        self.protocol = kind;
        if kind == Protocol::Direct {
            self.draft.proxy_pending = false;
        } else {
            self.proxy.update(cx, |input, cx| input.focus(w, cx));
        }
    }
    pub fn needs_direct(&self) -> bool {
        !self.draft.engine.proxy()
            && (self.draft.proxy_pending || self.protocol != Protocol::Direct)
    }
    pub fn proxy_url(&self, cx: &App) -> Result<String, &'static str> {
        if self.needs_direct() {
            return Err(l::confirm_direct());
        }
        self.protocol.url(&text(&self.proxy, cx), &self.draft.proxy)
    }
}

#[cfg(test)]
mod tests {
    use super::{Engine, Mode, Profile, Protocol};
    #[test]
    fn schemes_round_trip_and_ignore_hidden_fields() {
        for value in [
            "socks5://127.0.0.1:1080",
            "socks5h://[::1]:8080",
            "https://host:443",
            "http://host:8080",
        ] {
            let (kind, host) = Protocol::split(value).unwrap();
            assert_eq!(kind.url(host, value).unwrap(), value);
        }
        assert_eq!(Protocol::Direct.url("stale:8080", "").unwrap(), "");
        assert_eq!(
            Protocol::Https.url("host:443", "http://host:443").unwrap(),
            "https://host:443"
        );
        assert!(Protocol::Socks5.url("", "").is_err());
        assert!(Protocol::Http.url("ssh://host", "").is_err());
    }
    #[test]
    fn pending_is_never_direct_by_default() {
        let mut p = Profile::new("QA", Engine::Camoufox, Mode::Inside, 0);
        assert_eq!(Protocol::from_profile(&p).0, Protocol::Direct);
        p.proxy_pending = true;
        assert_eq!(Protocol::from_profile(&p).0, Protocol::Socks5);
    }
}
