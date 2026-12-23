//! The host half of per-host network filtering: an HTTP `CONNECT` proxy that listens on a Unix socket
//! in the command's scratch directory, decides every request against a [`NetworkFilter`], and records
//! what it decided.
//!
//! How a command reaches it, and why that is a boundary and not a convention: the command runs in an
//! empty network namespace (no route, no device but loopback). The launcher, which stays outside the
//! command's mount and PID namespaces but inside its network namespace, listens on `127.0.0.1:3128`
//! there and copies each connection to this socket. A program that honours `HTTPS_PROXY` reaches
//! the allowed hosts; a program that does not has no network at all. Nothing the command writes can
//! make the proxy connect anywhere the filter does not allow, because the filter runs here, in the
//! host, on the name the command sent, and the address it connects to is one *this* process looked up.
//!
//! What it does not do, said once: the tunnel is opaque, so the proxy cannot see that the bytes inside
//! it are TLS to the name that was asked for (a program can send anything to an allowed host, including
//! what it was able to read), and an allowed host that proxies for others is a way out.

use crate::netfilter::{
    MAX_REQUEST_BYTES, NetworkFilter, Request, UpstreamProxy, is_public, parse_request,
};
use std::io::{ErrorKind, Read, Write};
use std::net::{IpAddr, Shutdown, SocketAddr, TcpStream, ToSocketAddrs};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

/// How long a request may take to arrive, and a name to resolve, and one address to answer.
const HEADER_TIMEOUT: Duration = Duration::from_secs(10);
const RESOLVE_TIMEOUT: Duration = Duration::from_secs(10);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// A tunnel that moves nothing for this long is closed.
const IDLE_TIMEOUT: Duration = Duration::from_secs(300);
/// Tunnels open at once. A command that wants more is answered 503.
pub const MAX_TUNNELS: usize = 64;
/// Addresses tried for one name before giving up.
const MAX_ADDRESSES: usize = 4;
/// Events kept; the counts stay exact beyond it.
const MAX_EVENTS: usize = 200;

/// A connection from the command's side: a Unix socket (the Linux relay) or a loopback TCP socket (the
/// macOS profile allows exactly one loopback port). The proxy does the same thing with either.
trait Client: Read + Write + Send + Sized + 'static {
    fn duplicate(&self) -> std::io::Result<Self>;
    fn read_timeout(&self, limit: Option<Duration>);
    fn close_write(&self);
    fn close_read(&self);
}

macro_rules! client {
    ($stream:ty) => {
        impl Client for $stream {
            fn duplicate(&self) -> std::io::Result<Self> {
                self.try_clone()
            }
            fn read_timeout(&self, limit: Option<Duration>) {
                let _ = self.set_read_timeout(limit);
            }
            fn close_write(&self) {
                let _ = self.shutdown(Shutdown::Write);
            }
            fn close_read(&self) {
                let _ = self.shutdown(Shutdown::Read);
            }
        }
    };
}
client!(UnixStream);
client!(TcpStream);

/// What the proxy decided about one request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Allowed,
    Denied(String),
}

/// One request and what happened to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetEvent {
    /// The name asked for, or `<unparsed>` for a request that was not a `CONNECT`.
    pub host: String,
    pub port: u16,
    pub verdict: Verdict,
    /// Bytes the command sent and received through the tunnel.
    pub sent: u64,
    pub received: u64,
}

/// What the proxy did for one command.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NetSummary {
    pub allowed: u64,
    pub denied: u64,
    pub sent: u64,
    pub received: u64,
    /// The first 200 requests, in order (the counts stay exact beyond it).
    pub events: Vec<NetEvent>,
    pub truncated: bool,
}

struct Shared {
    filter: NetworkFilter,
    stop: AtomicBool,
    active: AtomicUsize,
    allowed: AtomicU64,
    denied: AtomicU64,
    sent: AtomicU64,
    received: AtomicU64,
    events: Mutex<Vec<NetEvent>>,
    truncated: AtomicBool,
}

impl Shared {
    fn new(filter: NetworkFilter) -> Arc<Self> {
        Arc::new(Self {
            filter,
            stop: AtomicBool::new(false),
            active: AtomicUsize::new(0),
            allowed: AtomicU64::new(0),
            denied: AtomicU64::new(0),
            sent: AtomicU64::new(0),
            received: AtomicU64::new(0),
            events: Mutex::new(Vec::new()),
            truncated: AtomicBool::new(false),
        })
    }

    /// Count a connection as allowed the moment it is, so that a report read while a tunnel is still
    /// open does not say fewer than were made. Returns where its event is, for [`Shared::finish`].
    fn open(&self, host: &str, port: u16) -> Option<usize> {
        self.allowed.fetch_add(1, Ordering::Relaxed);
        let mut events = self
            .events
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if events.len() < MAX_EVENTS {
            events.push(NetEvent {
                host: host.to_string(),
                port,
                verdict: Verdict::Allowed,
                sent: 0,
                received: 0,
            });
            Some(events.len() - 1)
        } else {
            self.truncated.store(true, Ordering::Relaxed);
            None
        }
    }

    /// Add what an allowed tunnel carried, when it ends.
    fn finish(&self, at: Option<usize>, sent: u64, received: u64) {
        self.sent.fetch_add(sent, Ordering::Relaxed);
        self.received.fetch_add(received, Ordering::Relaxed);
        if let Some(at) = at {
            let mut events = self
                .events
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(event) = events.get_mut(at) {
                event.sent = sent;
                event.received = received;
            }
        }
    }

    fn record(&self, event: NetEvent) {
        match event.verdict {
            Verdict::Allowed => self.allowed.fetch_add(1, Ordering::Relaxed),
            Verdict::Denied(_) => self.denied.fetch_add(1, Ordering::Relaxed),
        };
        self.sent.fetch_add(event.sent, Ordering::Relaxed);
        self.received.fetch_add(event.received, Ordering::Relaxed);
        let mut events = self
            .events
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if events.len() < MAX_EVENTS {
            events.push(event);
        } else {
            self.truncated.store(true, Ordering::Relaxed);
        }
    }
}

/// A running proxy. Dropping it stops accepting, closes nothing a command still holds open on its own
/// side, and removes the socket.
pub struct FilterProxy {
    shared: Arc<Shared>,
    /// Where it listens, which is also how it is woken to stop.
    listening: Listening,
    accept: Option<thread::JoinHandle<()>>,
}

#[derive(Clone, Debug)]
enum Listening {
    Socket(PathBuf),
    Loopback(u16),
}

impl std::fmt::Debug for FilterProxy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FilterProxy")
            .field("listening", &self.listening)
            .field("rules", &self.shared.filter.describe())
            .finish_non_exhaustive()
    }
}

impl FilterProxy {
    /// Listen on a new socket at `path`.
    ///
    /// # Errors
    /// The socket cannot be created (a path longer than the system allows, a directory that does not
    /// exist) or the accept thread cannot be started.
    pub fn start(filter: NetworkFilter, path: &Path) -> Result<Self, String> {
        let listener = UnixListener::bind(path)
            .map_err(|error| format!("cannot listen on {}: {error}", path.display()))?;
        let shared = Shared::new(filter);
        let accepting = Arc::clone(&shared);
        let accept = thread::Builder::new()
            .name("aporia-net-accept".to_string())
            .spawn(move || accept_loop(listener.incoming(), &accepting))
            .map_err(|error| format!("cannot start the proxy thread: {error}"))?;
        Ok(Self {
            shared,
            listening: Listening::Socket(path.to_path_buf()),
            accept: Some(accept),
        })
    }

    /// Listen on a free port of the host's loopback, for a view that can reach that one port and no
    /// other (the macOS profile). Any process on the host can connect to it, and is judged by the same
    /// allow-list; it is not a way to reach anything the list does not name.
    ///
    /// # Errors
    /// No port could be bound or the accept thread could not be started.
    pub fn start_loopback(filter: NetworkFilter) -> Result<Self, String> {
        let listener = std::net::TcpListener::bind("127.0.0.1:0")
            .map_err(|error| format!("cannot listen on the loopback: {error}"))?;
        let port = listener
            .local_addr()
            .map_err(|error| format!("cannot read the proxy's port: {error}"))?
            .port();
        let shared = Shared::new(filter);
        let accepting = Arc::clone(&shared);
        let accept = thread::Builder::new()
            .name("aporia-net-accept".to_string())
            .spawn(move || accept_loop(listener.incoming(), &accepting))
            .map_err(|error| format!("cannot start the proxy thread: {error}"))?;
        Ok(Self {
            shared,
            listening: Listening::Loopback(port),
            accept: Some(accept),
        })
    }

    /// The loopback port, if this proxy listens on one.
    #[must_use]
    pub fn port(&self) -> Option<u16> {
        match self.listening {
            Listening::Loopback(port) => Some(port),
            Listening::Socket(_) => None,
        }
    }

    /// Where the command's launcher connects.
    #[must_use]
    ///
    /// # Panics
    /// If this proxy listens on a loopback port and not on a socket; callers pick one or the other.
    pub fn socket(&self) -> &Path {
        match &self.listening {
            Listening::Socket(path) => path,
            Listening::Loopback(_) => panic!("this proxy listens on a loopback port, not a socket"),
        }
    }

    /// The rules this proxy applies, as written.
    #[must_use]
    pub fn rules(&self) -> Vec<String> {
        self.shared.filter.describe()
    }

    /// The upstream proxy's `host:port` (never its credentials), when the host reaches the internet
    /// through one.
    #[must_use]
    pub fn upstream_address(&self) -> Option<String> {
        self.shared
            .filter
            .upstream
            .as_ref()
            .map(UpstreamProxy::address)
    }

    /// Whether names that resolve to private addresses are allowed.
    #[must_use]
    pub fn allows_private_addresses(&self) -> bool {
        self.shared.filter.allow_private_addresses
    }

    /// Wait until no tunnel is open, or `limit` has passed. A command that has ended has closed its
    /// side of every tunnel, and each tunnel records itself as it finishes.
    pub fn settle(&self, limit: Duration) {
        let started = std::time::Instant::now();
        while self.shared.active.load(Ordering::Acquire) > 0 && started.elapsed() < limit {
            thread::sleep(Duration::from_millis(5));
        }
    }

    /// What has been decided so far. Safe to call while tunnels are open.
    #[must_use]
    pub fn summary(&self) -> NetSummary {
        let shared = &self.shared;
        NetSummary {
            allowed: shared.allowed.load(Ordering::Relaxed),
            denied: shared.denied.load(Ordering::Relaxed),
            sent: shared.sent.load(Ordering::Relaxed),
            received: shared.received.load(Ordering::Relaxed),
            events: shared
                .events
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone(),
            truncated: shared.truncated.load(Ordering::Relaxed),
        }
    }
}

impl Drop for FilterProxy {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        // Wake the accept loop, which is blocked in `accept`.
        match &self.listening {
            Listening::Socket(path) => {
                let _ = UnixStream::connect(path);
            }
            Listening::Loopback(port) => {
                let _ = TcpStream::connect(("127.0.0.1", *port));
            }
        }
        if let Some(handle) = self.accept.take() {
            let _ = handle.join();
        }
        if let Listening::Socket(path) = &self.listening {
            let _ = std::fs::remove_file(path);
        }
    }
}

fn accept_loop<C: Client>(
    incoming: impl Iterator<Item = std::io::Result<C>>,
    shared: &Arc<Shared>,
) {
    for stream in incoming {
        if shared.stop.load(Ordering::Relaxed) {
            return;
        }
        let Ok(stream) = stream else { continue };
        if shared.active.fetch_add(1, Ordering::AcqRel) >= MAX_TUNNELS {
            shared.active.fetch_sub(1, Ordering::AcqRel);
            let mut stream = stream;
            shared.record(NetEvent {
                host: "<unparsed>".to_string(),
                port: 0,
                verdict: Verdict::Denied(format!("more than {MAX_TUNNELS} tunnels open")),
                sent: 0,
                received: 0,
            });
            let _ =
                stream.write_all(b"HTTP/1.1 503 Service Unavailable\r\nConnection: close\r\n\r\n");
            continue;
        }
        let shared = Arc::clone(shared);
        let spawned = thread::Builder::new()
            .name("aporia-net-tunnel".to_string())
            .spawn({
                let shared = Arc::clone(&shared);
                move || {
                    serve(stream, &shared);
                    shared.active.fetch_sub(1, Ordering::AcqRel);
                }
            });
        if spawned.is_err() {
            shared.active.fetch_sub(1, Ordering::AcqRel);
        }
    }
}

fn status_text(status: u16) -> &'static str {
    match status {
        400 => "Bad Request",
        403 => "Forbidden",
        431 => "Request Header Fields Too Large",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        _ => "Error",
    }
}

fn answer(stream: &mut impl Write, status: u16, reason: &str) {
    // The reason is text this code wrote, never bytes the command sent, so it cannot split the header.
    let body = format!(
        "HTTP/1.1 {status} {}\r\nX-Aporia-Refused: {reason}\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
        status_text(status)
    );
    let _ = stream.write_all(body.as_bytes());
}

/// The request, or `None` for a connection that closed before it sent a byte: that is a probe or a
/// wake-up, not a request, and is not counted as one.
fn read_request<C: Client>(stream: &mut C) -> Option<Request> {
    let started = std::time::Instant::now();
    let mut bytes = Vec::new();
    let mut chunk = [0_u8; 1024];
    loop {
        if let Some(request) = parse_request(&bytes) {
            return Some(request);
        }
        // A deadline for the whole request, not for each read: a client that sends a byte every few
        // seconds does not keep a slot for hours.
        let Some(left) = HEADER_TIMEOUT
            .checked_sub(started.elapsed())
            .filter(|left| !left.is_zero())
        else {
            return Some(Request::Refused {
                status: 400,
                reason: "no complete request arrived in 10 seconds".to_string(),
            });
        };
        stream.read_timeout(Some(left));
        match stream.read(&mut chunk) {
            Ok(0) if bytes.is_empty() => return None,
            Ok(0) => {
                return Some(Request::Refused {
                    status: 400,
                    reason: "the connection closed in the middle of a request".to_string(),
                });
            }
            Ok(read) => bytes.extend_from_slice(&chunk[..read]),
            Err(error) => {
                return Some(Request::Refused {
                    status: 400,
                    reason: if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) {
                        "no complete request arrived in 10 seconds".to_string()
                    } else {
                        format!("cannot read the request: {error}")
                    },
                });
            }
        }
    }
}

fn serve<C: Client>(mut stream: C, shared: &Shared) {
    let Some(request) = read_request(&mut stream) else {
        return;
    };
    let (host, port, early) = match request {
        Request::Connect { host, port, early } => (host, port, early),
        Request::Refused { status, reason } => {
            // Recorded before it is answered: whoever sees the refusal can already read the count.
            shared.record(NetEvent {
                host: "<unparsed>".to_string(),
                port: 0,
                verdict: Verdict::Denied(reason.clone()),
                sent: 0,
                received: 0,
            });
            answer(&mut stream, status, &reason);
            return;
        }
    };
    let deny = |stream: &mut C, status: u16, reason: String| {
        shared.record(NetEvent {
            host: host.clone(),
            port,
            verdict: Verdict::Denied(reason.clone()),
            sent: 0,
            received: 0,
        });
        answer(stream, status, &reason);
    };
    if !shared.filter.allows(&host, port) {
        deny(
            &mut stream,
            403,
            format!("{host}:{port} is not on the allow-list"),
        );
        return;
    }
    let allow_private = shared.filter.allow_private_addresses;
    let connected = match &shared.filter.upstream {
        // The host has no direct route: the upstream proxy resolves the name and connects. An
        // address literal is still judged here, since there is nothing to resolve.
        Some(via) => match host.parse::<IpAddr>() {
            Ok(ip) if !is_public(ip) && !allow_private => {
                Err((403, format!("{host} is not on the public internet")))
            }
            _ => connect_through(via, &host, port).map_err(|reason| (502, reason)),
        },
        None => direct(&host, port, allow_private).map(|connected| (connected, Vec::new())),
    };
    let (upstream, early_down) = match connected {
        Ok(connected) => connected,
        Err((status, reason)) => {
            deny(&mut stream, status, reason);
            return;
        }
    };
    // Counted before the client is told, so whoever sees the 200 can already read the count.
    let at = shared.open(&host, port);
    if stream
        .write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
        .is_err()
        || (!early_down.is_empty() && stream.write_all(&early_down).is_err())
    {
        shared.finish(at, 0, 0);
        return;
    }
    let (sent, received) = tunnel(&stream, &upstream, &early);
    shared.finish(at, sent, received);
}

/// Resolve `host` here and connect to the first public address that answers.
fn direct(host: &str, port: u16, allow_private: bool) -> Result<TcpStream, (u16, String)> {
    let addresses = resolve(host, port).map_err(|reason| (502, reason))?;
    let (public, private): (Vec<SocketAddr>, Vec<SocketAddr>) = addresses
        .into_iter()
        .partition(|address| is_public(address.ip()));
    let candidates = if allow_private {
        public.into_iter().chain(private).collect::<Vec<_>>()
    } else {
        public
    };
    if candidates.is_empty() {
        return Err((
            403,
            format!("{host} resolves only to addresses that are not on the public internet"),
        ));
    }
    let mut last = String::from("no address answered");
    for address in candidates.into_iter().take(MAX_ADDRESSES) {
        match TcpStream::connect_timeout(&address, CONNECT_TIMEOUT) {
            Ok(connected) => return Ok(connected),
            Err(error) => last = format!("cannot connect: {}", error.kind()),
        }
    }
    Err((502, format!("{host}:{port}: {last}")))
}

/// Ask the host's own upstream proxy for a tunnel to `host:port`. Returns the connection and any bytes
/// the proxy sent after its answer.
fn connect_through(
    via: &UpstreamProxy,
    host: &str,
    port: u16,
) -> Result<(TcpStream, Vec<u8>), String> {
    let shown = via.address();
    let address = shown
        .to_socket_addrs()
        .map_err(|error| {
            format!(
                "cannot resolve the upstream proxy {shown}: {}",
                error.kind()
            )
        })?
        .next()
        .ok_or_else(|| format!("the upstream proxy {shown} has no address"))?;
    let mut stream = TcpStream::connect_timeout(&address, CONNECT_TIMEOUT)
        .map_err(|error| format!("cannot reach the upstream proxy {shown}: {}", error.kind()))?;
    let _ = stream.set_read_timeout(Some(HEADER_TIMEOUT));
    let mut request = format!("CONNECT {host}:{port} HTTP/1.1\r\nHost: {host}:{port}\r\n");
    if let Some(authorization) = via.authorization() {
        request.push_str("Proxy-Authorization: ");
        request.push_str(authorization);
        request.push_str("\r\n");
    }
    request.push_str("\r\n");
    stream
        .write_all(request.as_bytes())
        .map_err(|error| format!("cannot ask the upstream proxy: {}", error.kind()))?;
    let mut bytes = Vec::new();
    let mut chunk = [0_u8; 1024];
    let end = loop {
        if let Some(end) = bytes.windows(4).position(|window| window == b"\r\n\r\n") {
            break end;
        }
        if bytes.len() > MAX_REQUEST_BYTES {
            return Err("the upstream proxy's answer is longer than 8 KiB".to_string());
        }
        match stream.read(&mut chunk) {
            Ok(0) => return Err("the upstream proxy closed the connection".to_string()),
            Ok(read) => bytes.extend_from_slice(&chunk[..read]),
            Err(error) => {
                return Err(format!(
                    "no answer from the upstream proxy: {}",
                    error.kind()
                ));
            }
        }
    };
    let head = String::from_utf8_lossy(&bytes[..end]);
    let code = head
        .lines()
        .next()
        .unwrap_or("")
        .split(' ')
        .nth(1)
        .unwrap_or("?");
    if code != "200" {
        // The code only: a proxy's error page is its own, and may echo what it was sent.
        let code: String = code.chars().take(3).collect();
        return Err(format!(
            "the upstream proxy answered {code} for {host}:{port}"
        ));
    }
    let _ = stream.set_read_timeout(None);
    Ok((stream, bytes[end + 4..].to_vec()))
}

/// Resolve a name or an address literal, giving up after [`RESOLVE_TIMEOUT`]. The resolver is the
/// host's; the command never has one.
fn resolve(host: &str, port: u16) -> Result<Vec<SocketAddr>, String> {
    if let Ok(ip) = host.parse::<IpAddr>() {
        return Ok(vec![SocketAddr::new(ip, port)]);
    }
    let (sender, receiver) = mpsc::channel();
    let name = host.to_string();
    thread::spawn(move || {
        let found = (name.as_str(), port)
            .to_socket_addrs()
            .map(Iterator::collect::<Vec<_>>)
            .map_err(|error| error.kind().to_string());
        let _ = sender.send(found);
    });
    match receiver.recv_timeout(RESOLVE_TIMEOUT) {
        Ok(Ok(found)) if !found.is_empty() => Ok(found),
        Ok(Ok(_)) => Err(format!("{host} has no address")),
        Ok(Err(kind)) => Err(format!("cannot resolve {host}: {kind}")),
        Err(_) => Err(format!("resolving {host} took more than 10 seconds")),
    }
}

/// Copy both ways until either side closes or goes quiet. Returns the bytes sent and received.
fn tunnel<C: Client>(client: &C, upstream: &TcpStream, early: &[u8]) -> (u64, u64) {
    client.read_timeout(Some(IDLE_TIMEOUT));
    let _ = upstream.set_read_timeout(Some(IDLE_TIMEOUT));
    let received = {
        let (Ok(mut from), Ok(mut to)) = (upstream.try_clone(), client.duplicate()) else {
            return (0, 0);
        };
        thread::spawn(move || {
            let total = copy(&mut from, &mut to);
            to.close_write();
            let _ = from.shutdown(Shutdown::Read);
            total
        })
    };
    let mut sent = 0;
    let (Ok(mut from), Ok(mut to)) = (client.duplicate(), upstream.try_clone()) else {
        return (0, 0);
    };
    if !early.is_empty() && to.write_all(early).is_ok() {
        sent += early.len() as u64;
    }
    sent += copy(&mut from, &mut to);
    let _ = to.shutdown(Shutdown::Write);
    from.close_read();
    (sent, received.join().unwrap_or(0))
}

fn copy(from: &mut impl Read, to: &mut impl Write) -> u64 {
    let mut buffer = [0_u8; 16 * 1024];
    let mut total = 0;
    loop {
        match from.read(&mut buffer) {
            Ok(0) | Err(_) => return total,
            Ok(read) => {
                if to.write_all(&buffer[..read]).is_err() {
                    return total;
                }
                total += read as u64;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("aporia-netproxy-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A TCP server on loopback that echoes what it reads, uppercased.
    fn echo_server() -> (u16, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buffer = [0_u8; 256];
                while let Ok(read) = stream.read(&mut buffer) {
                    if read == 0 {
                        break;
                    }
                    let upper: Vec<u8> = buffer[..read].to_ascii_uppercase();
                    if stream.write_all(&upper).is_err() {
                        break;
                    }
                }
            }
        });
        (port, handle)
    }

    fn ask(socket: &Path, request: &str) -> (String, UnixStream) {
        let mut stream = UnixStream::connect(socket).unwrap();
        stream.write_all(request.as_bytes()).unwrap();
        let mut head = Vec::new();
        let mut byte = [0_u8; 1];
        while !head.ends_with(b"\r\n\r\n") {
            if stream.read(&mut byte).unwrap_or(0) == 0 {
                break;
            }
            head.push(byte[0]);
        }
        (String::from_utf8_lossy(&head).to_string(), stream)
    }

    #[test]
    fn an_allowed_name_is_tunnelled_and_counted() {
        let dir = scratch("allowed");
        let (port, server) = echo_server();
        let filter = NetworkFilter::parse([format!("127.0.0.1:{port}")])
            .unwrap()
            .with_private_addresses();
        let proxy = FilterProxy::start(filter, &dir.join("net.sock")).unwrap();
        let (head, mut stream) = ask(
            proxy.socket(),
            &format!("CONNECT 127.0.0.1:{port} HTTP/1.1\r\n\r\n"),
        );
        assert!(head.starts_with("HTTP/1.1 200"), "{head}");
        stream.write_all(b"hello").unwrap();
        let mut reply = [0_u8; 5];
        stream.read_exact(&mut reply).unwrap();
        assert_eq!(&reply, b"HELLO");
        drop(stream);
        server.join().unwrap();
        // The connection is counted when it is made; what it carried is added when it closes.
        proxy.settle(Duration::from_secs(5));
        let summary = proxy.summary();
        assert_eq!(summary.allowed, 1);
        assert_eq!(summary.denied, 0);
        assert_eq!((summary.sent, summary.received), (5, 5));
        assert_eq!(summary.events[0].host, "127.0.0.1");
    }

    #[test]
    fn a_name_that_is_not_listed_is_refused_and_never_resolved() {
        let dir = scratch("denied");
        let filter = NetworkFilter::parse(["crates.io"]).unwrap();
        let proxy = FilterProxy::start(filter, &dir.join("net.sock")).unwrap();
        let (head, _) = ask(
            proxy.socket(),
            "CONNECT example.invalid:443 HTTP/1.1\r\n\r\n",
        );
        assert!(head.starts_with("HTTP/1.1 403"), "{head}");
        assert!(head.contains("not on the allow-list"), "{head}");
        let summary = proxy.summary();
        assert_eq!((summary.allowed, summary.denied), (0, 1));
        assert_eq!(summary.events[0].host, "example.invalid");
        assert!(matches!(summary.events[0].verdict, Verdict::Denied(_)));
    }

    #[test]
    fn an_allowed_name_that_resolves_to_a_private_address_is_refused_by_default() {
        let dir = scratch("private");
        let (port, _server) = echo_server();
        let filter = NetworkFilter::parse([format!("127.0.0.1:{port}")]).unwrap();
        let proxy = FilterProxy::start(filter, &dir.join("net.sock")).unwrap();
        let (head, _) = ask(
            proxy.socket(),
            &format!("CONNECT 127.0.0.1:{port} HTTP/1.1\r\n\r\n"),
        );
        assert!(head.starts_with("HTTP/1.1 403"), "{head}");
        assert!(head.contains("not on the public internet"), "{head}");
    }

    #[test]
    fn requests_that_are_not_connect_are_refused_and_recorded() {
        let dir = scratch("plain");
        let filter = NetworkFilter::parse(["crates.io"]).unwrap();
        let proxy = FilterProxy::start(filter, &dir.join("net.sock")).unwrap();
        let (head, _) = ask(
            proxy.socket(),
            "GET http://crates.io/ HTTP/1.1\r\nHost: crates.io\r\n\r\n",
        );
        assert!(head.starts_with("HTTP/1.1 403"), "{head}");
        assert_eq!(proxy.summary().denied, 1);
        assert_eq!(proxy.summary().events[0].host, "<unparsed>");
    }

    /// A stand-in for the host's own proxy: answers one CONNECT, checks the credential it was sent,
    /// then echoes. Returns its port and the `CONNECT` line it saw.
    fn fake_upstream(
        status: &'static str,
        expect_authorization: Option<&'static str>,
    ) -> (u16, thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut head = Vec::new();
            let mut byte = [0_u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                if stream.read(&mut byte).unwrap_or(0) == 0 {
                    break;
                }
                head.push(byte[0]);
            }
            let head = String::from_utf8_lossy(&head).to_string();
            if let Some(expected) = expect_authorization {
                assert!(
                    head.contains(&format!("Proxy-Authorization: {expected}")),
                    "{head}"
                );
            }
            stream
                .write_all(format!("HTTP/1.1 {status}\r\n\r\n").as_bytes())
                .unwrap();
            if status.starts_with("200") {
                let mut buffer = [0_u8; 64];
                while let Ok(read) = stream.read(&mut buffer) {
                    if read == 0 || stream.write_all(&buffer[..read]).is_err() {
                        break;
                    }
                }
            }
            head.lines().next().unwrap_or("").to_string()
        });
        (port, handle)
    }

    #[test]
    fn through_an_upstream_proxy_the_name_is_not_resolved_here_and_the_credential_is_sent() {
        let dir = scratch("upstream");
        let (port, upstream) = fake_upstream("200 OK", Some("Basic dXNlcjpwYXNz"));
        let filter = NetworkFilter::parse(["only-the-upstream-can-resolve-this.example"])
            .unwrap()
            .with_upstream(
                UpstreamProxy::parse(&format!("http://user:pass@127.0.0.1:{port}")).unwrap(),
            );
        let proxy = FilterProxy::start(filter, &dir.join("net.sock")).unwrap();
        assert_eq!(proxy.upstream_address(), Some(format!("127.0.0.1:{port}")));
        let (head, mut stream) = ask(
            proxy.socket(),
            "CONNECT only-the-upstream-can-resolve-this.example:443 HTTP/1.1\r\n\r\n",
        );
        assert!(head.starts_with("HTTP/1.1 200"), "{head}");
        stream.write_all(b"ping").unwrap();
        let mut reply = [0_u8; 4];
        stream.read_exact(&mut reply).unwrap();
        assert_eq!(&reply, b"ping");
        drop(stream);
        let line = upstream.join().unwrap();
        assert_eq!(
            line,
            "CONNECT only-the-upstream-can-resolve-this.example:443 HTTP/1.1"
        );
        proxy.settle(Duration::from_secs(5));
        let summary = proxy.summary();
        assert_eq!(summary.allowed, 1);
        let shown = format!("{summary:?}{proxy:?}");
        assert!(
            !shown.contains("pass") && !shown.contains("dXNl"),
            "{shown}"
        );
    }

    #[test]
    fn an_upstream_that_refuses_is_a_refusal_with_its_code_and_nothing_else() {
        let dir = scratch("upstream-refuses");
        let (port, upstream) = fake_upstream("407 Proxy Authentication Required", None);
        let filter = NetworkFilter::parse(["crates.io"])
            .unwrap()
            .with_upstream(UpstreamProxy::parse(&format!("http://127.0.0.1:{port}")).unwrap());
        let proxy = FilterProxy::start(filter, &dir.join("net.sock")).unwrap();
        let (head, _) = ask(proxy.socket(), "CONNECT crates.io:443 HTTP/1.1\r\n\r\n");
        assert!(head.starts_with("HTTP/1.1 502"), "{head}");
        assert!(head.contains("upstream proxy answered 407"), "{head}");
        upstream.join().unwrap();
        assert_eq!(proxy.summary().denied, 1);
    }

    #[test]
    fn an_address_literal_is_judged_here_even_through_an_upstream_proxy() {
        let dir = scratch("upstream-literal");
        let filter = NetworkFilter::parse(["10.0.0.5"])
            .unwrap()
            .with_upstream(UpstreamProxy::parse("http://127.0.0.1:9").unwrap());
        let proxy = FilterProxy::start(filter, &dir.join("net.sock")).unwrap();
        let (head, _) = ask(proxy.socket(), "CONNECT 10.0.0.5:443 HTTP/1.1\r\n\r\n");
        assert!(head.starts_with("HTTP/1.1 403"), "{head}");
        assert!(head.contains("not on the public internet"), "{head}");
    }

    #[test]
    fn a_connection_is_counted_as_allowed_while_its_tunnel_is_still_open() {
        let dir = scratch("open-count");
        let (port, server) = echo_server();
        let filter = NetworkFilter::parse([format!("127.0.0.1:{port}")])
            .unwrap()
            .with_private_addresses();
        let proxy = FilterProxy::start(filter, &dir.join("net.sock")).unwrap();
        let (head, stream) = ask(
            proxy.socket(),
            &format!("CONNECT 127.0.0.1:{port} HTTP/1.1\r\n\r\n"),
        );
        assert!(head.starts_with("HTTP/1.1 200"), "{head}");
        // The tunnel is open and has carried nothing; a report read now must still say one was made.
        assert_eq!(proxy.summary().allowed, 1);
        drop(stream);
        server.join().unwrap();
    }

    #[test]
    fn a_request_that_trickles_in_is_cut_off_at_the_deadline_not_per_read() {
        let dir = scratch("trickle");
        let proxy = FilterProxy::start(
            NetworkFilter::parse(["crates.io"]).unwrap(),
            &dir.join("net.sock"),
        )
        .unwrap();
        let mut stream = UnixStream::connect(proxy.socket()).unwrap();
        let started = std::time::Instant::now();
        // Seven seconds' worth of bytes, one a second, each inside any per-read timeout.
        for byte in b"CONNECT" {
            if stream.write_all(&[*byte]).is_err() {
                break;
            }
            thread::sleep(Duration::from_millis(1_500));
            if started.elapsed() > Duration::from_secs(12) {
                break;
            }
        }
        let mut answer = String::new();
        let _ = stream.read_to_string(&mut answer);
        assert!(answer.starts_with("HTTP/1.1 400"), "{answer}");
        assert!(answer.contains("no complete request"), "{answer}");
        assert!(started.elapsed() < Duration::from_secs(14));
    }

    #[test]
    fn dropping_the_proxy_removes_its_socket() {
        let dir = scratch("drop");
        let path = dir.join("net.sock");
        let proxy =
            FilterProxy::start(NetworkFilter::parse(["crates.io"]).unwrap(), &path).unwrap();
        assert!(path.exists());
        drop(proxy);
        assert!(!path.exists());
    }
}
