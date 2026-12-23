//! Per-host network filtering: which hosts a command may reach, stated as data, and the decision about
//! one `CONNECT` request. Nothing in this file touches a socket, so every rule is tested without one;
//! the proxy that applies it is `netproxy.rs`.
//!
//! The grant is a list of rules. A rule names a host (`crates.io`), or every subdomain of one
//! (`*.crates.io`, which does **not** include `crates.io` itself), and optionally a port
//! (`crates.io:443`, default 443). An IPv4 literal is a host too. Nothing else is allowed: there is no
//! "everything except", and an empty list allows nothing.
//!
//! The decision is made on the name the command asked for, by the host, before any address is looked
//! up. What the name then resolves to is checked separately ([`is_public`]): an allowed name that
//! resolves to the host's own loopback, a private network or a cloud metadata address is refused unless
//! the policy says private addresses are allowed, so an allow-list cannot be turned into a way to reach
//! the machine's own services.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// The port a rule means when it names none: the HTTPS port.
pub const DEFAULT_PORT: u16 = 443;

/// The loopback port inside a Linux view where the relay to the filtering proxy listens. Fixed, because
/// the view's network namespace is empty and the port can be nothing else's.
pub const RELAY_PORT: u16 = 3128;

/// The most a `CONNECT` request line and its headers may take before the request is refused.
pub const MAX_REQUEST_BYTES: usize = 8 * 1024;

/// One thing a command may reach.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostRule {
    host: String,
    /// `*.host`: any name under `host`, but not `host`.
    subdomains: bool,
    port: u16,
}

impl HostRule {
    /// Read `host`, `host:port`, `*.host` or `*.host:port`.
    ///
    /// # Errors
    /// A name that is not a plausible DNS name or an IPv4 address, a wildcard anywhere but the whole
    /// first label, an IPv6 literal, or a port that is not a number from 1 to 65535.
    pub fn parse(text: &str) -> Result<Self, String> {
        let text = text.trim();
        if text.is_empty() {
            return Err("an empty host".to_string());
        }
        if text.contains('[') || text.matches(':').count() > 1 {
            return Err(format!(
                "`{text}`: IPv6 literals are not supported in a host rule; name the host"
            ));
        }
        let (name, port) = match text.split_once(':') {
            Some((name, port)) => (
                name,
                port.parse::<u16>()
                    .ok()
                    .filter(|port| *port != 0)
                    .ok_or_else(|| {
                        format!("`{text}`: the port must be a number from 1 to 65535")
                    })?,
            ),
            None => (text, DEFAULT_PORT),
        };
        let (subdomains, name) = match name.strip_prefix("*.") {
            Some(rest) => (true, rest),
            None => (false, name),
        };
        let host = normalise(name).ok_or_else(|| {
            format!("`{text}`: not a host name (letters, digits, `-` and `.` only; a `*` may only be the whole first label as `*.`)")
        })?;
        if subdomains && host.parse::<Ipv4Addr>().is_ok() {
            return Err(format!("`{text}`: an address has no subdomains"));
        }
        if !subdomains && !host.contains('.') && host.parse::<Ipv4Addr>().is_err() {
            // `localhost`, `db`, `intranet`: a single label is a name on the host's own network, and
            // it is the one kind of name a person is most likely to type by mistake.
            return Err(format!(
                "`{text}`: a name with no dot is a name on the host's own network; write the full name"
            ));
        }
        Ok(Self {
            host,
            subdomains,
            port,
        })
    }

    /// Does this rule allow a connection to `host:port`? `host` must already be [`normalise`]d.
    #[must_use]
    pub fn allows(&self, host: &str, port: u16) -> bool {
        if port != self.port {
            return false;
        }
        if self.subdomains {
            host.len() > self.host.len() + 1
                && host.ends_with(&self.host)
                && host.as_bytes()[host.len() - self.host.len() - 1] == b'.'
        } else {
            host == self.host
        }
    }

    /// Does every connection `other` allows also pass this rule? True for the same rule, and for a
    /// wildcard and any rule on the same port that names a host under it. Used to tell whether a plan's
    /// request for hosts asks for more than the plan a person already approved.
    #[must_use]
    pub fn covers(&self, other: &Self) -> bool {
        if self.port != other.port {
            return false;
        }
        if self == other {
            return true;
        }
        if self.subdomains {
            other.host.len() > self.host.len() + 1
                && other.host.ends_with(&self.host)
                && other.host.as_bytes()[other.host.len() - self.host.len() - 1] == b'.'
        } else {
            !other.subdomains && self.host == other.host
        }
    }

    /// The rule as it was written, normalised: `*.crates.io` or `crates.io:8443`.
    #[must_use]
    pub fn describe(&self) -> String {
        let star = if self.subdomains { "*." } else { "" };
        if self.port == DEFAULT_PORT {
            format!("{star}{}", self.host)
        } else {
            format!("{star}{}:{}", self.host, self.port)
        }
    }
}

/// Lower-case a host name and strip one trailing dot, or say it is not a plausible host name: ASCII
/// letters, digits, `-` and `_`, in dot-separated labels of 1 to 63 bytes, 253 bytes in all. Internationalised
/// names are written in their `xn--` form.
#[must_use]
pub fn normalise(name: &str) -> Option<String> {
    let name = name.strip_suffix('.').unwrap_or(name);
    if name.is_empty() || name.len() > 253 {
        return None;
    }
    let lower = name.to_ascii_lowercase();
    let ok = lower.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            && !label.starts_with('-')
            && !label.ends_with('-')
    });
    ok.then_some(lower)
}

/// Named lists of the hosts a toolchain's default registry uses, so that "this build may fetch its
/// dependencies" is one word and not a lookup. Each was measured against the real service with the
/// toolchain itself, from inside the view, with nothing else allowed (`aporia-cli/tests/real_network.rs`,
/// run by hand: it needs the internet). They name the *public default registry* and nothing more: a git
/// dependency, a private registry or a mirror needs its own host.
pub const PRESETS: [(&str, &[&str]); 4] = [
    ("rust", &["index.crates.io", "static.crates.io"]),
    ("python", &["pypi.org", "files.pythonhosted.org"]),
    ("node", &["registry.npmjs.org"]),
    ("go", &["proxy.golang.org", "sum.golang.org"]),
];

/// The hosts of a preset (`rust`, with or without the `@`), or `None` for a name that is not one.
#[must_use]
pub fn preset(name: &str) -> Option<&'static [&'static str]> {
    let name = name.strip_prefix('@').unwrap_or(name);
    PRESETS
        .iter()
        .find(|(known, _)| *known == name)
        .map(|(_, hosts)| *hosts)
}

/// An HTTP proxy the host itself must go through to reach the internet (a corporate or cloud proxy).
/// The filter's own proxy asks it for a tunnel to each allowed host, so the allow-list still decides
/// *which* hosts and the upstream proxy decides *how* to reach them. The credentials, if the URL had
/// any, are used by the host process only: they are never in the view, never printed, and never in a
/// record.
#[derive(Clone, PartialEq, Eq)]
pub struct UpstreamProxy {
    host: String,
    port: u16,
    authorization: Option<String>,
}

impl std::fmt::Debug for UpstreamProxy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpstreamProxy")
            .field("address", &self.address())
            .field("credentials", &self.authorization.is_some())
            .finish_non_exhaustive()
    }
}

impl UpstreamProxy {
    /// Read `http://[user:password@]host:port` (the port defaults to 80 and is usually given).
    ///
    /// # Errors
    /// Any other scheme (an `https://` or SOCKS proxy is not supported), an empty or malformed host
    /// or a bad port. The message never contains the credentials.
    pub fn parse(url: &str) -> Result<Self, String> {
        let rest = url
            .strip_prefix("http://")
            .ok_or("an upstream proxy must be an http:// URL (https:// and SOCKS proxies are not supported)")?;
        let rest = rest.trim_end_matches('/');
        let (credentials, address) = match rest.rsplit_once('@') {
            Some((credentials, address)) => (Some(credentials), address),
            None => (None, rest),
        };
        if address.contains('/') || address.contains('[') {
            return Err("an upstream proxy URL is http://[user:password@]host:port".to_string());
        }
        let (host, port) = match address.rsplit_once(':') {
            Some((host, port)) => (
                host,
                port.parse::<u16>()
                    .ok()
                    .filter(|port| *port != 0)
                    .ok_or("the upstream proxy's port is not a number from 1 to 65535")?,
            ),
            None => (address, 80),
        };
        let host = normalise(host)
            .ok_or("the upstream proxy's host is not a host name or an IPv4 address")?;
        Ok(Self {
            host,
            port,
            authorization: credentials
                .map(|credentials| format!("Basic {}", base64(&percent_decode(credentials)))),
        })
    }

    /// `host:port`, with nothing secret in it.
    #[must_use]
    pub fn address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }

    /// The value of a `Proxy-Authorization` header, if the URL had credentials.
    #[must_use]
    pub fn authorization(&self) -> Option<&str> {
        self.authorization.as_deref()
    }
}

/// `%40` is `@` in the userinfo of a URL: the credentials are sent as the proxy knows them.
fn percent_decode(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let hex = |at: usize| bytes.get(at).and_then(|b| char::from(*b).to_digit(16));
        if bytes[index] == b'%'
            && let (Some(high), Some(low)) = (hex(index + 1), hex(index + 2))
        {
            out.push(u8::try_from(high * 16 + low).unwrap_or(b'%'));
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    out
}

/// Standard base64, for a `Basic` credential. Small enough not to be worth a dependency.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        out.push(char::from(ALPHABET[(n >> 18) as usize & 63]));
        out.push(char::from(ALPHABET[(n >> 12) as usize & 63]));
        out.push(if chunk.len() > 1 {
            char::from(ALPHABET[(n >> 6) as usize & 63])
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            char::from(ALPHABET[n as usize & 63])
        } else {
            '='
        });
    }
    out
}

/// The grant: the rules, and whether an allowed name may resolve to a private address.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NetworkFilter {
    pub rules: Vec<HostRule>,
    /// A proxy the host reaches the internet through, when it has no direct route.
    pub upstream: Option<UpstreamProxy>,
    /// Allow a name that resolves to loopback, a private range, link-local (the cloud metadata
    /// address is there) or any other address that is not on the public internet. Off by default, and
    /// named in the report when it is on.
    pub allow_private_addresses: bool,
}

impl NetworkFilter {
    /// Build a filter from rule texts.
    ///
    /// # Errors
    /// The first rule that does not parse, and an empty list (which would allow nothing and is
    /// almost certainly a mistake: leave the grant off instead).
    pub fn parse<I, S>(rules: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut parsed: Vec<HostRule> = Vec::new();
        for text in rules {
            let text = text.as_ref().trim();
            // `@rust` stands for the hosts it names; the filter, the record and the report hold the
            // hosts, so a later change to a preset cannot change what an old session was granted.
            let expanded: Vec<&str> = if let Some(name) = text.strip_prefix('@') {
                preset(name)
                    .ok_or_else(|| {
                        let known: Vec<&str> = PRESETS.iter().map(|(name, _)| *name).collect();
                        format!(
                            "`{text}` is not a preset (the presets are {})",
                            known.join(", ")
                        )
                    })?
                    .to_vec()
            } else {
                vec![text]
            };
            for text in expanded {
                let rule = HostRule::parse(text)?;
                if !parsed.contains(&rule) {
                    parsed.push(rule);
                }
            }
        }
        if parsed.is_empty() {
            return Err("a host filter needs at least one host".to_string());
        }
        Ok(Self {
            rules: parsed,
            upstream: None,
            allow_private_addresses: false,
        })
    }

    /// Reach the allowed hosts through this proxy instead of directly. The name is still judged here;
    /// resolving it, and so judging the address it resolves to, becomes the upstream proxy's business
    /// (an address literal is still checked here).
    #[must_use]
    pub fn with_upstream(mut self, upstream: UpstreamProxy) -> Self {
        self.upstream = Some(upstream);
        self
    }

    /// Use the proxy this process's own environment names (`HTTPS_PROXY`, then `https_proxy`), if any.
    ///
    /// # Errors
    /// A variable that is set and is not an `http://` proxy URL: a guess would send the allow-list's
    /// traffic somewhere nobody asked for.
    pub fn with_upstream_from_env(self) -> Result<Self, String> {
        for name in ["HTTPS_PROXY", "https_proxy"] {
            if let Ok(value) = std::env::var(name)
                && !value.is_empty()
            {
                let upstream = UpstreamProxy::parse(&value).map_err(|reason| {
                    format!("{name} is set but cannot be used as the upstream proxy: {reason}")
                })?;
                return Ok(self.with_upstream(upstream));
            }
        }
        Ok(self)
    }

    /// Also allow names that resolve to private addresses.
    #[must_use]
    pub fn with_private_addresses(mut self) -> Self {
        self.allow_private_addresses = true;
        self
    }

    /// Is `host:port` on the list? `host` need not be normalised.
    #[must_use]
    pub fn allows(&self, host: &str, port: u16) -> bool {
        normalise(host).is_some_and(|host| self.rules.iter().any(|rule| rule.allows(&host, port)))
    }

    /// The rules, one text each, as the record keeps them.
    #[must_use]
    pub fn describe(&self) -> Vec<String> {
        self.rules.iter().map(HostRule::describe).collect()
    }
}

/// What a request asked for, or why it is not a request this proxy serves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
    /// `CONNECT host:port`, with whatever bytes the client sent after the blank line.
    Connect {
        host: String,
        port: u16,
        early: Vec<u8>,
    },
    /// Not served, with the status line to answer and the reason to record.
    Refused { status: u16, reason: String },
}

/// Parse the start of an HTTP proxy request. `bytes` is what has been read so far: `None` means it
/// does not yet hold a whole header and more should be read.
#[must_use]
pub fn parse_request(bytes: &[u8]) -> Option<Request> {
    let end = bytes.windows(4).position(|window| window == b"\r\n\r\n");
    let Some(end) = end else {
        if bytes.len() >= MAX_REQUEST_BYTES {
            return Some(Request::Refused {
                status: 431,
                reason: "the request header is longer than 8 KiB".to_string(),
            });
        }
        return None;
    };
    let early = bytes[end + 4..].to_vec();
    let head = &bytes[..end];
    let line = head.split(|b| *b == b'\r').next().unwrap_or(&[]);
    let Ok(line) = std::str::from_utf8(line) else {
        return Some(refuse(400, "the request line is not text"));
    };
    let mut parts = line.split(' ');
    let (method, target, version) = (parts.next(), parts.next(), parts.next());
    let (Some(method), Some(target), Some(version), None) = (method, target, version, parts.next())
    else {
        return Some(refuse(400, "not an HTTP request line"));
    };
    if !version.starts_with("HTTP/1.") {
        return Some(refuse(400, "not an HTTP/1.x request"));
    }
    if !method.eq_ignore_ascii_case("CONNECT") {
        return Some(refuse(
            403,
            "only HTTPS through CONNECT is served; a plain HTTP request is refused",
        ));
    }
    let Some((host, port)) = target.rsplit_once(':') else {
        return Some(refuse(400, "CONNECT needs host:port"));
    };
    let Ok(port) = port.parse::<u16>() else {
        return Some(refuse(400, "CONNECT needs a numeric port"));
    };
    if host.starts_with('[') {
        return Some(refuse(403, "IPv6 literals are refused"));
    }
    let Some(host) = normalise(host) else {
        return Some(refuse(400, "not a host name"));
    };
    Some(Request::Connect { host, port, early })
}

fn refuse(status: u16, reason: &str) -> Request {
    Request::Refused {
        status,
        reason: reason.to_string(),
    }
}

/// Is this address one on the public internet? Everything a name could resolve to that reaches the
/// host's own machine or its local network is `false`: loopback, the unspecified address, private
/// ranges, shared address space (100.64/10), link-local (which holds the cloud metadata service at
/// 169.254.169.254), multicast and broadcast, documentation and benchmarking ranges, IPv6 unique-local
/// and link-local, and an IPv6 address that embeds one of those.
#[must_use]
pub fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => public_v4(ip),
        IpAddr::V6(ip) => public_v6(ip),
    }
}

fn public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !(ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_multicast()
        || ip.is_documentation()
        || a == 0
        || (a == 100 && (64..=127).contains(&b)) // shared address space, RFC 6598
        || (a == 192 && b == 0 && c == 0) // IETF protocol assignments
        || (a == 198 && (b == 18 || b == 19)) // benchmarking
        || a >= 240) // reserved
}

fn public_v6(ip: Ipv6Addr) -> bool {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return public_v4(v4);
    }
    let segments = ip.segments();
    // 64:ff9b::/96 (NAT64) and 2002::/16 (6to4) carry an IPv4 address in them.
    if segments[0] == 0x0064 && segments[1] == 0xff9b {
        let [a, b] = segments[6].to_be_bytes();
        let [c, d] = segments[7].to_be_bytes();
        return public_v4(Ipv4Addr::new(a, b, c, d));
    }
    if segments[0] == 0x2002 {
        let [a, b] = segments[1].to_be_bytes();
        let [c, d] = segments[2].to_be_bytes();
        return public_v4(Ipv4Addr::new(a, b, c, d));
    }
    !(ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_multicast()
        || (segments[0] & 0xfe00) == 0xfc00 // unique local
        || (segments[0] & 0xffc0) == 0xfe80 // link-local
        || (segments[0] == 0x2001 && segments[1] == 0x0db8)) // documentation
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(text: &str) -> HostRule {
        HostRule::parse(text).unwrap()
    }

    #[test]
    fn a_rule_names_a_host_and_a_port() {
        assert!(rule("crates.io").allows("crates.io", 443));
        assert!(!rule("crates.io").allows("crates.io", 80));
        assert!(rule("crates.io:8443").allows("crates.io", 8443));
        assert!(!rule("crates.io:8443").allows("crates.io", 443));
        assert!(!rule("crates.io").allows("index.crates.io", 443));
        assert!(!rule("crates.io").allows("crates.io.evil.example", 443));
        assert!(!rule("crates.io").allows("evilcrates.io", 443));
    }

    #[test]
    fn a_wildcard_is_subdomains_only() {
        let rule = rule("*.crates.io");
        assert!(rule.allows("index.crates.io", 443));
        assert!(rule.allows("a.b.crates.io", 443));
        assert!(
            !rule.allows("crates.io", 443),
            "the apex is not a subdomain"
        );
        assert!(!rule.allows("evilcrates.io", 443), "no dot, no subdomain");
        assert!(!rule.allows("crates.io.evil.example", 443));
        assert_eq!(rule.describe(), "*.crates.io");
    }

    #[test]
    fn a_rule_covers_what_it_allows_and_a_wildcard_covers_what_is_under_it() {
        let covers = |a: &str, b: &str| rule(a).covers(&rule(b));
        assert!(covers("crates.io", "crates.io"));
        assert!(covers("*.crates.io", "index.crates.io"));
        assert!(covers("*.crates.io", "a.b.crates.io"));
        assert!(covers("*.crates.io", "*.crates.io"));
        assert!(covers("*.crates.io", "*.index.crates.io"));
        assert!(
            !covers("*.crates.io", "crates.io"),
            "the apex is not under its own wildcard"
        );
        assert!(
            !covers("crates.io", "*.crates.io"),
            "one host does not cover its subdomains"
        );
        assert!(!covers("crates.io", "index.crates.io"));
        assert!(!covers("crates.io", "crates.io:8443"));
        assert!(!covers("*.crates.io", "evilcrates.io"));
    }

    #[test]
    fn a_preset_expands_to_its_hosts_and_the_filter_holds_the_hosts() {
        let filter = NetworkFilter::parse(["@rust", "example.org"]).unwrap();
        assert_eq!(
            filter.describe(),
            vec![
                "index.crates.io".to_string(),
                "static.crates.io".to_string(),
                "example.org".to_string()
            ]
        );
        assert!(filter.allows("static.crates.io", 443));
        assert!(
            !filter.allows("crates.io", 443),
            "the preset is the registry's hosts, not every host of the project"
        );
        // Two presets and a host already in one collapse.
        let both = NetworkFilter::parse(["@rust", "@rust", "index.crates.io", "@python"]).unwrap();
        assert_eq!(both.rules.len(), 4);
        for name in ["@nonexistent", "@", "@Rust"] {
            let error = NetworkFilter::parse([name]).unwrap_err();
            assert!(
                error.contains("not a preset") && error.contains("rust"),
                "{name}: {error}"
            );
        }
        // Every preset is made of rules the grammar accepts, and no name appears twice.
        let mut seen = Vec::new();
        for (name, hosts) in PRESETS {
            assert!(!seen.contains(&name), "{name} is defined twice");
            seen.push(name);
            assert!(preset(name).is_some() && preset(&format!("@{name}")).is_some());
            for host in hosts {
                assert!(HostRule::parse(host).is_ok(), "{name}: {host}");
            }
        }
    }

    #[test]
    fn rules_that_are_mistakes_are_refused_when_written() {
        for bad in [
            "",
            " ",
            "*",
            "*.",
            "a*.example.com",
            "ex*mple.com",
            "*.*.example.com",
            "localhost",
            "intranet",
            "[::1]",
            "[::1]:443",
            "::1",
            "example.com:0",
            "example.com:99999",
            "example.com:https",
            "exa mple.com",
            "exämple.com",
            "-bad.example.com",
            "bad-.example.com",
            "a..b.example.com",
            "*.10.0.0.1",
        ] {
            assert!(HostRule::parse(bad).is_err(), "`{bad}` should be refused");
        }
        assert!(NetworkFilter::parse(Vec::<String>::new()).is_err());
    }

    #[test]
    fn names_compare_case_insensitively_and_ignore_one_trailing_dot() {
        let filter = NetworkFilter::parse(["Crates.IO"]).unwrap();
        assert!(filter.allows("CRATES.io.", 443));
        assert!(!filter.allows("crates.io..", 443));
        assert!(!filter.allows("", 443));
        assert_eq!(filter.describe(), vec!["crates.io".to_string()]);
    }

    #[test]
    fn duplicate_rules_collapse_and_an_address_is_a_host() {
        let filter =
            NetworkFilter::parse(["crates.io", "CRATES.io", "93.184.216.34:8080"]).unwrap();
        assert_eq!(filter.rules.len(), 2);
        assert!(filter.allows("93.184.216.34", 8080));
        assert!(!filter.allows("93.184.216.35", 8080));
    }

    #[test]
    fn a_connect_request_is_parsed_with_the_bytes_after_it() {
        let request = b"CONNECT Crates.IO:443 HTTP/1.1\r\nHost: crates.io\r\n\r\n\x16\x03\x01";
        assert_eq!(
            parse_request(request),
            Some(Request::Connect {
                host: "crates.io".to_string(),
                port: 443,
                early: vec![0x16, 0x03, 0x01],
            })
        );
        assert_eq!(
            parse_request(b"CONNECT crates.io:443 HTTP/1.1\r\nHost"),
            None
        );
    }

    #[test]
    fn anything_but_connect_to_a_name_is_refused_with_a_reason() {
        let refused = |bytes: &[u8]| match parse_request(bytes) {
            Some(Request::Refused { status, reason }) => (status, reason),
            other => panic!("expected a refusal, got {other:?}"),
        };
        assert_eq!(
            refused(b"GET http://crates.io/ HTTP/1.1\r\n\r\n").0,
            403,
            "plain HTTP is not served"
        );
        assert_eq!(refused(b"CONNECT crates.io HTTP/1.1\r\n\r\n").0, 400);
        assert_eq!(refused(b"CONNECT crates.io:abc HTTP/1.1\r\n\r\n").0, 400);
        assert_eq!(refused(b"CONNECT [::1]:443 HTTP/1.1\r\n\r\n").0, 403);
        assert_eq!(refused(b"CONNECT bad host:443 HTTP/1.1\r\n\r\n").0, 400);
        assert_eq!(refused(b"CONNECT a:443 HTTP/2\r\n\r\n").0, 400);
        assert_eq!(refused(b"\xff\xfe\r\n\r\n").0, 400);
        let long = vec![b'a'; MAX_REQUEST_BYTES];
        assert_eq!(refused(&long).0, 431);
    }

    #[test]
    fn an_upstream_proxy_url_is_parsed_and_its_credentials_stay_secret() {
        let plain = UpstreamProxy::parse("http://10.0.0.1:3128").unwrap();
        assert_eq!(plain.address(), "10.0.0.1:3128");
        assert_eq!(plain.authorization(), None);
        let with = UpstreamProxy::parse("http://user:p%40ss@proxy.example.com:8080/").unwrap();
        assert_eq!(with.address(), "proxy.example.com:8080");
        // base64("user:p@ss"): the URL percent-encoded the `@`
        assert_eq!(with.authorization(), Some("Basic dXNlcjpwQHNz"));
        let shown = format!("{with:?}");
        assert!(
            !shown.contains("user")
                && !shown.contains("p%40ss")
                && !shown.contains("dXNl")
                && !shown.contains("p@ss"),
            "{shown}"
        );
        assert!(shown.contains("credentials: true"), "{shown}");
        assert_eq!(
            UpstreamProxy::parse("http://proxy.example.com")
                .unwrap()
                .address(),
            "proxy.example.com:80"
        );
        for bad in [
            "https://proxy.example.com:8080",
            "socks5://h:1",
            "proxy:8080",
            "http://:8080",
            "http://h:0",
            "http://h:x",
            "http://h/path",
            "http://[::1]:80",
        ] {
            assert!(
                UpstreamProxy::parse(bad).is_err(),
                "`{bad}` should be refused"
            );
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
            assert_eq!(base64(input.as_bytes()), expected);
        }
    }

    #[test]
    fn only_public_addresses_are_public() {
        for private in [
            "127.0.0.1",
            "127.255.255.254",
            "0.0.0.0",
            "10.1.2.3",
            "172.16.0.1",
            "172.31.255.255",
            "192.168.1.1",
            "169.254.169.254", // cloud metadata
            "100.64.0.1",
            "100.127.255.255",
            "224.0.0.1",
            "255.255.255.255",
            "192.0.2.1",
            "198.51.100.1",
            "203.0.113.9",
            "198.18.0.1",
            "240.0.0.1",
            "::1",
            "::",
            "fc00::1",
            "fd12:3456::1",
            "fe80::1",
            "ff02::1",
            "2001:db8::1",
            "::ffff:127.0.0.1",
            "::ffff:10.0.0.1",
            "::ffff:169.254.169.254",
            "64:ff9b::7f00:1",
            "2002:7f00:1::1",
        ] {
            let ip: IpAddr = private.parse().unwrap();
            assert!(!is_public(ip), "{private} must not count as public");
        }
        for public in [
            "93.184.216.34",
            "8.8.8.8",
            "1.1.1.1",
            "172.15.255.255",
            "172.32.0.1",
            "100.63.255.255",
            "100.128.0.1",
            "2606:2800:220:1:248:1893:25c8:1946",
            "::ffff:8.8.8.8",
        ] {
            let ip: IpAddr = public.parse().unwrap();
            assert!(is_public(ip), "{public} should count as public");
        }
    }

    /// A small deterministic generator, so a failing input can be reproduced from the seed alone.
    struct Xorshift(u64);

    impl Xorshift {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }

        fn below(&mut self, bound: usize) -> usize {
            usize::try_from(self.next() % bound as u64).unwrap_or(0)
        }
    }

    #[test]
    fn no_byte_string_makes_the_request_parser_panic_or_yield_a_host_that_is_not_normal() {
        let mut random = Xorshift(0x9E37_79B9_7F4A_7C15);
        // Valid requests, mutated: the interesting inputs are the ones near a valid one.
        let templates: [&[u8]; 3] = [
            b"CONNECT crates.io:443 HTTP/1.1\r\nHost: crates.io\r\n\r\n",
            b"CONNECT *.Example.COM.:8443 HTTP/1.0\r\n\r\n\x16\x03\x01",
            b"CONNECT 93.184.216.34:443 HTTP/1.1\r\nProxy-Connection: keep-alive\r\n\r\n",
        ];
        let pieces: [&[u8]; 12] = [
            b"CONNECT ",
            b" HTTP/1.1",
            b"\r\n\r\n",
            b"\r\n",
            b":443",
            b":",
            b"[::1]",
            b"..",
            b"-",
            b"*.",
            b"\xff",
            b"\0",
        ];
        let (mut connects, mut refusals) = (0, 0);
        for _ in 0..20_000 {
            let mut bytes = templates[random.below(templates.len())].to_vec();
            for _ in 0..random.below(5) {
                let at = random.below(bytes.len() + 1);
                match random.below(4) {
                    0 if !bytes.is_empty() => {
                        bytes.remove(at.min(bytes.len() - 1));
                    }
                    1 => bytes.insert(at, u8::try_from(random.next() & 0xff).unwrap_or(0)),
                    2 => {
                        let piece = pieces[random.below(pieces.len())];
                        bytes.splice(at..at, piece.iter().copied());
                    }
                    _ => bytes.truncate(at),
                }
            }
            match parse_request(&bytes) {
                Some(Request::Connect { host, .. }) => {
                    connects += 1;
                    assert_eq!(
                        normalise(&host).as_deref(),
                        Some(host.as_str()),
                        "{bytes:?}"
                    );
                    assert!(host.is_ascii() && host.len() <= 253, "{bytes:?}");
                }
                Some(Request::Refused { status, reason }) => {
                    refusals += 1;
                    assert!(
                        (400..500).contains(&status) && !reason.is_empty(),
                        "{bytes:?}"
                    );
                }
                None => {}
            }
        }
        // The mutations reach both outcomes often, or the loop proves nothing.
        assert!(
            connects > 1_000 && refusals > 1_000,
            "{connects} connects, {refusals} refusals"
        );
    }

    #[test]
    fn rule_matching_agrees_with_a_plain_reference_on_random_names() {
        let mut random = Xorshift(0x1234_5678_9ABC_DEF1);
        let labels = ["a", "b", "crates", "io", "evil", "x-y", "com", "example"];
        let name = |random: &mut Xorshift| {
            (0..=random.below(4))
                .map(|_| labels[random.below(labels.len())])
                .collect::<Vec<_>>()
                .join(".")
        };
        for _ in 0..20_000 {
            let base = name(&mut random);
            let wildcard = random.below(2) == 0;
            let text = format!("{}{base}", if wildcard { "*." } else { "" });
            let Ok(rule) = HostRule::parse(&text) else {
                continue;
            };
            let candidate = name(&mut random);
            // The reference: a wildcard allows exactly the names that end in ".base" and are longer.
            let reference = if wildcard {
                candidate.ends_with(&format!(".{base}"))
            } else {
                candidate == base
            };
            assert_eq!(
                rule.allows(&candidate, DEFAULT_PORT),
                reference,
                "{text} vs {candidate}"
            );
            assert!(
                !rule.allows(&candidate, DEFAULT_PORT + 1),
                "{text}: only its own port"
            );
            // A rule always covers itself, and covering implies allowing: whatever `other` allows,
            // `rule` allows too.
            assert!(rule.covers(&rule), "{text}");
            if let Ok(other) = HostRule::parse(&candidate)
                && rule.covers(&other)
            {
                assert!(
                    rule.allows(&candidate, DEFAULT_PORT),
                    "{text} covers {candidate}"
                );
            }
        }
    }

    #[test]
    fn no_text_makes_rule_parsing_panic() {
        let mut random = Xorshift(0xDEAD_BEEF_CAFE_F00D);
        let alphabet: Vec<char> = "ab.-_*:[]0123456789 \u{e9}\u{4e2d}\t".chars().collect();
        for _ in 0..20_000 {
            let text: String = (0..random.below(20))
                .map(|_| alphabet[random.below(alphabet.len())])
                .collect();
            if let Ok(rule) = HostRule::parse(&text) {
                // Whatever was accepted can be written back and read again as the same rule.
                assert_eq!(HostRule::parse(&rule.describe()), Ok(rule), "{text:?}");
            }
        }
    }
}
