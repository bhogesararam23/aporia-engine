//! Reaching an HTTPS endpoint through an HTTP proxy.
//!
//! Most corporate and CI networks, and managed sandboxes, send outbound HTTPS through a proxy, and
//! may inject credentials or re-terminate TLS there. A client that connects straight to the provider
//! never reaches the proxy and fails in whatever way the network fails direct connections.
//!
//! The proxy is read from `HTTPS_PROXY` / `https_proxy` (the lower-case name wins, as it does for
//! `curl`) and bypassed for hosts named in `NO_PROXY` / `no_proxy`. The tunnel is an HTTP `CONNECT`
//! made before the TLS handshake, so the proxy never sees the request and the platform still verifies
//! the provider's certificate end to end.
//!
//! What is deliberately not here: an `https://` or `socks5://` proxy (refused, naming the scheme),
//! and a proxy URL's credentials anywhere but the `Proxy-Authorization` header. They are not in
//! [`Proxy`]'s debug form, an error message or the provider's label, so they cannot reach a record.

use super::ProviderError;
use super::wire;
use std::io::{Read, Write};
use std::time::Instant;

/// How much of a proxy's answer to `CONNECT` is read before giving up: a status line and a few
/// headers, never a body.
const MAX_HEAD: usize = 16 * 1024;

/// An HTTP proxy to tunnel through.
#[derive(Clone, PartialEq, Eq)]
pub struct Proxy {
    host: String,
    port: u16,
    /// The `Proxy-Authorization` header value, when the URL carried credentials.
    authorization: Option<String>,
}

impl std::fmt::Debug for Proxy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Proxy")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("has_credentials", &self.authorization.is_some())
            .finish()
    }
}

impl Proxy {
    /// Read `http://[user[:password]@]host[:port]`. Nothing in the refusal repeats the text it was
    /// given, because that text may hold a password.
    pub fn parse(url: &str) -> Result<Self, ProviderError> {
        let bad =
            |why: &str| ProviderError::Malformed(format!("the proxy URL is not usable: {why}"));
        let url = url.trim();
        let rest = if let Some(rest) = url.strip_prefix("http://") {
            rest
        } else if url.starts_with("https://") {
            return Err(bad(
                "an https:// proxy is not supported; use an http:// proxy (the tunnel it opens is still TLS)",
            ));
        } else if url.contains("://") {
            return Err(bad("only an http:// proxy is supported"));
        } else {
            // `host:port` with no scheme is how many environments write it.
            url
        };
        let rest = rest.trim_end_matches('/');
        if rest.contains('/') || rest.contains('?') || rest.contains('#') {
            return Err(bad("it must be a host and port, with no path"));
        }
        let (userinfo, authority) = match rest.rfind('@') {
            Some(at) => (Some(&rest[..at]), &rest[at + 1..]),
            None => (None, rest),
        };
        let (host, port) =
            split_host_port(authority).ok_or_else(|| bad("the host or port is malformed"))?;
        let authorization = match userinfo {
            None => None,
            Some(info) => {
                let decoded =
                    percent_decode(info).ok_or_else(|| bad("the credentials are malformed"))?;
                if decoded.contains('\r') || decoded.contains('\n') {
                    return Err(bad("the credentials contain a newline"));
                }
                Some(format!("Basic {}", base64(decoded.as_bytes())))
            }
        };
        Ok(Self {
            host,
            port,
            authorization,
        })
    }

    /// The proxy the environment names for a request to `target_host`, or `None`: no proxy is set,
    /// the host is loopback, or `NO_PROXY` lists it.
    ///
    /// A loopback host is never proxied. A proxy cannot reach the machine's own loopback interface
    /// (it would connect to *its* loopback), and a local test or model server is the common case
    /// where the variable is set for everything else.
    pub fn from_env(target_host: &str) -> Result<Option<Self>, ProviderError> {
        Self::resolve(target_host, |name| std::env::var(name).ok())
    }

    /// [`Self::from_env`] with the environment supplied, so it can be tested without touching the
    /// process's own.
    pub fn resolve(
        target_host: &str,
        var: impl Fn(&str) -> Option<String>,
    ) -> Result<Option<Self>, ProviderError> {
        let Some((name, value)) = ["https_proxy", "HTTPS_PROXY"].into_iter().find_map(|name| {
            var(name)
                .filter(|v| !v.trim().is_empty())
                .map(|v| (name, v))
        }) else {
            return Ok(None);
        };
        if is_loopback(target_host) {
            return Ok(None);
        }
        let no_proxy = var("no_proxy")
            .filter(|v| !v.trim().is_empty())
            .or_else(|| var("NO_PROXY"))
            .unwrap_or_default();
        if bypassed(target_host, &no_proxy) {
            return Ok(None);
        }
        Self::parse(&value).map(Some).map_err(|error| match error {
            ProviderError::Malformed(reason) => {
                ProviderError::Malformed(format!("`{name}`: {reason}"))
            }
            other => other,
        })
    }

    /// `host:port`, for a label or an error. Never carries credentials.
    #[must_use]
    pub fn address(&self) -> String {
        if self.host.contains(':') {
            format!("[{}]:{}", self.host, self.port)
        } else {
            format!("{}:{}", self.host, self.port)
        }
    }

    /// Connect to the proxy and ask it to open a tunnel to `host:port`, all within `deadline`. On
    /// success the returned stream is the tunnel, ready for the TLS handshake.
    pub fn tunnel(
        &self,
        host: &str,
        port: u16,
        deadline: Instant,
    ) -> Result<wire::Deadlined, ProviderError> {
        let mut stream =
            wire::connect(&self.host, self.port, deadline).map_err(|error| match error {
                ProviderError::Unreachable(reason) => {
                    ProviderError::Unreachable(format!("the proxy: {reason}"))
                }
                other => other,
            })?;
        let target = if host.contains(':') {
            format!("[{host}]:{port}")
        } else {
            format!("{host}:{port}")
        };
        let mut request = format!("CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n");
        if let Some(authorization) = &self.authorization {
            request.push_str("Proxy-Authorization: ");
            request.push_str(authorization);
            request.push_str("\r\n");
        }
        request.push_str("\r\n");
        stream.write_all(request.as_bytes()).map_err(|error| {
            io_error(
                &format!("sending CONNECT to the proxy at {}", self.address()),
                &error,
            )
        })?;
        let head = read_head(&mut stream).map_err(|error| {
            io_error(
                &format!("reading the proxy's answer at {}", self.address()),
                &error,
            )
        })?;
        let status_line = head.lines().next().unwrap_or_default();
        let mut words = status_line.split_whitespace();
        let version = words.next().unwrap_or_default();
        let code = words.next().and_then(|word| word.parse::<u16>().ok());
        match code {
            Some(200..=299) if version.starts_with("HTTP/") => Ok(stream),
            Some(code) => {
                let reason = words.collect::<Vec<_>>().join(" ");
                Err(ProviderError::Status(
                    code,
                    format!(
                        "the proxy at {} refused the tunnel to {target}{}",
                        self.address(),
                        if reason.is_empty() {
                            String::new()
                        } else {
                            format!(": {reason}")
                        }
                    ),
                ))
            }
            None => Err(ProviderError::Malformed(format!(
                "the proxy at {} did not answer CONNECT with an HTTP status",
                self.address()
            ))),
        }
    }
}

fn io_error(action: &str, error: &std::io::Error) -> ProviderError {
    if matches!(
        error.kind(),
        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
    ) {
        ProviderError::Timeout
    } else {
        ProviderError::Unreachable(format!("{action}: {error}"))
    }
}

/// Read up to the blank line that ends a response head, one byte at a time so nothing past it (the
/// start of the tunnelled stream) is consumed.
fn read_head(stream: &mut impl Read) -> std::io::Result<String> {
    let mut head = Vec::new();
    let mut byte = [0_u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        if head.len() >= MAX_HEAD {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "the proxy's answer has no end to its headers",
            ));
        }
        if stream.read(&mut byte)? == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "the proxy closed the connection before answering",
            ));
        }
        head.push(byte[0]);
    }
    Ok(String::from_utf8_lossy(&head).into_owned())
}

fn split_host_port(authority: &str) -> Option<(String, u16)> {
    if authority.is_empty() {
        return None;
    }
    if let Some(rest) = authority.strip_prefix('[') {
        let (host, after) = rest.split_once(']')?;
        let port = match after.strip_prefix(':') {
            Some(port) => port.parse().ok()?,
            None if after.is_empty() => 80,
            None => return None,
        };
        return (!host.is_empty()).then(|| (host.to_string(), port));
    }
    match authority.rsplit_once(':') {
        Some((host, port)) if !host.contains(':') && !host.is_empty() => {
            Some((host.to_string(), port.parse().ok()?))
        }
        Some(_) => None,
        None => Some((authority.to_string(), 80)),
    }
}

fn is_loopback(host: &str) -> bool {
    let bare = host.trim_start_matches('[').trim_end_matches(']');
    bare.eq_ignore_ascii_case("localhost")
        || bare
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
}

/// Whether `NO_PROXY` (a comma-separated list) excludes `host`. An entry matches the host itself or
/// a name below it (`example.com` and `.example.com` both match `api.example.com`); `*` matches
/// everything; a port on an entry is ignored. Address ranges (CIDR) are not interpreted.
#[must_use]
pub fn bypassed(host: &str, no_proxy: &str) -> bool {
    let host = host
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_ascii_lowercase();
    no_proxy.split(',').map(str::trim).any(|entry| {
        if entry.is_empty() {
            return false;
        }
        if entry == "*" {
            return true;
        }
        let entry = entry.to_ascii_lowercase();
        let name = match entry.rsplit_once(':') {
            Some((name, port))
                if port.chars().all(|c| c.is_ascii_digit()) && !name.contains(':') =>
            {
                name
            }
            _ => entry.as_str(),
        };
        let name = name.trim_start_matches('.');
        !name.is_empty() && (host == name || host.ends_with(&format!(".{name}")))
    })
}

fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' {
            let pair = text.get(at + 1..at + 3)?;
            out.push(u8::from_str_radix(pair, 16).ok()?);
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn base64(input: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        out.push(ALPHABET[(n >> 18) as usize & 63] as char);
        out.push(ALPHABET[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            ALPHABET[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            ALPHABET[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_string())
        }
    }

    #[test]
    fn base64_matches_the_standard_vectors() {
        for (input, expected) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(input.as_bytes()), expected, "{input:?}");
        }
    }

    /// A proxy URL with credentials, assembled at run time: these are placeholders, and a literal
    /// `scheme://user:password@host` in the source is what secret scanners are built to flag.
    fn with_credentials(scheme: &str, user: &str, password: &str, rest: &str) -> String {
        format!("{scheme}://{user}:{password}@{rest}")
    }

    #[test]
    fn a_proxy_url_is_read_with_its_port_and_credentials() {
        let proxy = Proxy::parse(&with_credentials(
            "http",
            "user",
            "p%40ss",
            "proxy.example:3128/",
        ))
        .expect("parses");
        assert_eq!(proxy.address(), "proxy.example:3128");
        assert_eq!(
            proxy.authorization.as_deref(),
            Some(&*format!("Basic {}", base64(b"user:p@ss")))
        );
        let bare =
            Proxy::parse("proxy.example").expect("a bare host is how some environments write it");
        assert_eq!(bare.address(), "proxy.example:80");
        assert!(
            Proxy::parse("http://[::1]:8080")
                .expect("ipv6")
                .address()
                .starts_with("[::1]")
        );
    }

    #[test]
    fn the_credentials_are_in_no_debug_form_and_no_refusal() {
        let proxy = Proxy::parse(&with_credentials(
            "http",
            "alice",
            "hunter2",
            "proxy.example:3128",
        ))
        .expect("parses");
        let shown = format!("{proxy:?}");
        assert!(
            !shown.contains("hunter2") && !shown.contains("alice"),
            "{shown}"
        );
        assert!(shown.contains("has_credentials: true"), "{shown}");
        for (scheme, rest) in [
            ("https", "proxy.example"),
            ("socks5", "proxy.example"),
            ("http", "proxy.example/path"),
            ("http", ":3128"),
            ("http", "proxy.example:notaport"),
        ] {
            let bad = with_credentials(scheme, "alice", "hunter2", rest);
            let error = Proxy::parse(&bad).expect_err(&bad).to_string();
            assert!(
                !error.contains("hunter2") && !error.contains("alice"),
                "{bad}: {error}"
            );
        }
    }

    #[test]
    fn only_an_http_proxy_is_accepted_and_the_refusal_says_which_scheme_is_wrong() {
        let https = Proxy::parse("https://proxy.example").expect_err("https proxy");
        assert!(
            https
                .to_string()
                .contains("https:// proxy is not supported"),
            "{https}"
        );
        let socks = Proxy::parse("socks5://proxy.example").expect_err("socks");
        assert!(
            socks.to_string().contains("only an http:// proxy"),
            "{socks}"
        );
    }

    #[test]
    fn the_environment_is_read_in_curls_order_and_the_bypass_rules_apply() {
        let target = "api.provider.example";
        assert_eq!(Proxy::resolve(target, env(&[])).expect("ok"), None);
        let lower_wins = Proxy::resolve(
            target,
            env(&[
                ("https_proxy", "http://lower:1"),
                ("HTTPS_PROXY", "http://upper:2"),
            ]),
        )
        .expect("ok")
        .expect("a proxy");
        assert_eq!(lower_wins.address(), "lower:1");
        let upper = Proxy::resolve(target, env(&[("HTTPS_PROXY", "http://upper:2")]))
            .expect("ok")
            .expect("a proxy");
        assert_eq!(upper.address(), "upper:2");
        // An empty variable is unset, not a proxy named "".
        assert_eq!(
            Proxy::resolve(target, env(&[("HTTPS_PROXY", "  ")])).expect("ok"),
            None
        );

        let both =
            |no_proxy: &'static str| [("HTTPS_PROXY", "http://upper:2"), ("NO_PROXY", no_proxy)];
        assert_eq!(
            Proxy::resolve(target, env(&both("provider.example"))).expect("ok"),
            None
        );
        assert_eq!(
            Proxy::resolve(target, env(&both(".provider.example, other"))).expect("ok"),
            None
        );
        assert_eq!(Proxy::resolve(target, env(&both("*"))).expect("ok"), None);
        assert!(
            Proxy::resolve(target, env(&both("other.example")))
                .expect("ok")
                .is_some()
        );
        // A suffix must be a whole label: `vider.example` does not exclude `provider.example`.
        assert!(
            Proxy::resolve("provider.example", env(&both("vider.example")))
                .expect("ok")
                .is_some()
        );
    }

    #[test]
    fn loopback_is_never_proxied() {
        for host in ["localhost", "LOCALHOST", "127.0.0.1", "[::1]", "::1"] {
            assert_eq!(
                Proxy::resolve(host, env(&[("HTTPS_PROXY", "http://proxy:1")])).expect("ok"),
                None,
                "{host}"
            );
        }
    }

    #[test]
    fn a_malformed_variable_names_the_variable_and_not_its_value() {
        let error = Proxy::resolve(
            "api.provider.example",
            env(&[(
                "HTTPS_PROXY",
                &with_credentials("https", "bob", "secret", "proxy"),
            )]),
        )
        .expect_err("refused")
        .to_string();
        assert!(error.contains("`HTTPS_PROXY`"), "{error}");
        assert!(
            !error.contains("secret") && !error.contains("bob"),
            "{error}"
        );
    }
}
