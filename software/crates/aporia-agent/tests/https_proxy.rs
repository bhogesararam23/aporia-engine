//! The HTTPS provider through an HTTP proxy: a real `CONNECT` tunnel to a real local TLS server.
//!
//! The proxy here is a thread that reads the `CONNECT`, answers it, and then copies bytes both ways
//! to the TLS server, which is `native-tls`'s own acceptor with the committed test-only certificate.
//! The client still verifies that certificate through an added root, so what is exercised is the
//! tunnel and nothing else: the request and the TLS handshake travel inside it.

use aporia_agent::provider::https::HttpsProvider;
use aporia_agent::provider::proxy::Proxy;
use aporia_agent::provider::{Message, ModelProvider, ModelRequest, ProviderError};
use native_tls::TlsAcceptor;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

#[path = "common/tls.rs"]
mod tls;

const SECRET: &str = "swordfish";
const KEY: &str = "not-a-real-key";

/// A TLS server that answers every request on every connection with one completion.
fn tls_server(answer: &'static str) -> (SocketAddr, Arc<Mutex<u32>>) {
    let listener = TcpListener::bind(("localhost", 0)).expect("bind");
    let addr = listener.local_addr().expect("addr");
    let acceptor = TlsAcceptor::new(tls::identity()).expect("acceptor");
    let served = Arc::new(Mutex::new(0));
    let count = Arc::clone(&served);
    std::thread::spawn(move || {
        while let Ok((stream, _)) = listener.accept() {
            let Ok(mut stream) = acceptor.accept(stream) else {
                continue;
            };
            let mut seen = Vec::new();
            let mut chunk = [0_u8; 4096];
            while !seen.windows(4).any(|w| w == b"\r\n\r\n") {
                match stream.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => seen.extend_from_slice(&chunk[..n]),
                }
            }
            // The body follows the head; the test server does not need it, only to have read the head.
            let body = format!(
                r#"{{"choices":[{{"message":{{"role":"assistant","content":"{answer}"}}}}]}}"#
            );
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.flush();
            *count.lock().expect("lock") += 1;
        }
    });
    (addr, served)
}

/// What the proxy was asked, as text.
#[derive(Clone, Debug, Default)]
struct Asked {
    request_line: String,
    proxy_authorization: Option<String>,
    connections: u32,
}

enum Behaviour {
    /// Answer 200 and tunnel to this address.
    Tunnel(SocketAddr),
    /// Answer with this status line and close.
    Refuse(&'static str),
    /// Read the request and say nothing.
    Silent,
}

struct MockProxy {
    addr: SocketAddr,
    asked: Arc<Mutex<Asked>>,
    _handle: JoinHandle<()>,
}

fn proxy(behaviour: Behaviour) -> MockProxy {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind");
    let addr = listener.local_addr().expect("addr");
    let asked = Arc::new(Mutex::new(Asked::default()));
    let sink = Arc::clone(&asked);
    let handle = std::thread::spawn(move || {
        while let Ok((mut client, _)) = listener.accept() {
            let mut head = Vec::new();
            let mut byte = [0_u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                match client.read(&mut byte) {
                    Ok(1) => head.push(byte[0]),
                    _ => break,
                }
            }
            let text = String::from_utf8_lossy(&head).to_string();
            {
                let mut asked = sink.lock().expect("lock");
                asked.connections += 1;
                asked.request_line = text.lines().next().unwrap_or_default().to_string();
                asked.proxy_authorization = text.lines().find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    name.trim()
                        .eq_ignore_ascii_case("proxy-authorization")
                        .then(|| value.trim().to_string())
                });
            }
            match &behaviour {
                Behaviour::Refuse(status) => {
                    let _ = write!(client, "HTTP/1.1 {status}\r\nContent-Length: 0\r\n\r\n");
                }
                Behaviour::Silent => std::thread::sleep(Duration::from_secs(3)),
                Behaviour::Tunnel(target) => {
                    let Ok(upstream) = TcpStream::connect(target) else {
                        continue;
                    };
                    let _ = client.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n");
                    let (mut c2, mut u2) = (
                        client.try_clone().expect("clone"),
                        upstream.try_clone().expect("clone"),
                    );
                    let (mut c1, mut u1) = (client, upstream);
                    let up = std::thread::spawn(move || {
                        let _ = std::io::copy(&mut c1, &mut u1);
                        let _ = u1.shutdown(std::net::Shutdown::Write);
                    });
                    let _ = std::io::copy(&mut u2, &mut c2);
                    let _ = c2.shutdown(std::net::Shutdown::Write);
                    let _ = up.join();
                }
            }
        }
    });
    MockProxy {
        addr,
        asked,
        _handle: handle,
    }
}

fn provider(target: SocketAddr, proxy: &MockProxy, credentials: bool) -> HttpsProvider {
    let url = if credentials {
        format!(
            "{}://alice:{SECRET}@127.0.0.1:{}",
            "http",
            proxy.addr.port()
        )
    } else {
        format!("http://127.0.0.1:{}", proxy.addr.port())
    };
    HttpsProvider::new(
        &format!("https://localhost:{}/v1", target.port()),
        "test-model",
        4_000,
    )
    .expect("client")
    .with_root_certificate_pem(&tls::fixture().cert_pem)
    .expect("root")
    .with_api_key(KEY.to_string())
    .expect("key")
    .with_proxy(Some(Proxy::parse(&url).expect("proxy url")))
}

fn request() -> ModelRequest {
    ModelRequest {
        messages: vec![Message::user("hello")],
        tools: Vec::new(),
    }
}

#[test]
fn a_request_goes_through_the_connect_tunnel_and_is_answered_by_the_provider() {
    let (target, served) = tls_server("through the tunnel");
    let proxy = proxy(Behaviour::Tunnel(target));
    let mut client = provider(target, &proxy, false);
    let response = client.complete(&request()).expect("complete");
    assert_eq!(response.content.as_deref(), Some("through the tunnel"));
    assert_eq!(*served.lock().expect("lock"), 1);
    let asked = proxy.asked.lock().expect("lock").clone();
    assert_eq!(
        asked.request_line,
        format!("CONNECT localhost:{} HTTP/1.1", target.port())
    );
    assert_eq!(asked.proxy_authorization, None);
}

#[test]
fn proxy_credentials_travel_only_in_the_proxy_authorization_header() {
    let (target, _served) = tls_server("ok");
    let proxy = proxy(Behaviour::Tunnel(target));
    let mut client = provider(target, &proxy, true);
    let label = client.describe();
    let debug = format!("{client:?}");
    for shown in [&label, &debug] {
        assert!(
            !shown.contains(SECRET) && !shown.contains("alice"),
            "{shown}"
        );
    }
    assert!(
        label.contains("via proxy 127.0.0.1:"),
        "the record names the proxy: {label}"
    );
    client.complete(&request()).expect("complete");
    let asked = proxy.asked.lock().expect("lock").clone();
    // The expected header is encoded here, independently of the crate's own encoder.
    let encoded = {
        const ALPHABET: &[u8; 64] =
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let bytes = format!("alice:{SECRET}").into_bytes();
        let mut out = String::new();
        for chunk in bytes.chunks(3) {
            let n = chunk.iter().fold(0_u32, |n, b| (n << 8) | u32::from(*b))
                << (8 * (3 - chunk.len()));
            for i in 0..=chunk.len() {
                out.push(char::from(ALPHABET[((n >> (18 - 6 * i)) & 63) as usize]));
            }
            out.extend(std::iter::repeat_n('=', 3 - chunk.len()));
        }
        out
    };
    assert_eq!(
        asked.proxy_authorization.as_deref(),
        Some(format!("Basic {encoded}").as_str())
    );
}

#[test]
fn a_proxy_that_refuses_the_tunnel_is_named_not_mistaken_for_the_provider_and_not_retried() {
    let (target, served) = tls_server("never reached");
    let proxy = proxy(Behaviour::Refuse("407 Proxy Authentication Required"));
    let mut client = provider(target, &proxy, true);
    let error = client.complete(&request()).expect_err("refused");
    match &error {
        ProviderError::Status(407, text) => {
            assert!(text.contains("the proxy at 127.0.0.1:"), "{text}");
            assert!(text.contains("Proxy Authentication Required"), "{text}");
        }
        other => panic!("expected the proxy's 407, got {other:?}"),
    }
    let shown = error.to_string();
    assert!(!shown.contains(SECRET) && !shown.contains(KEY), "{shown}");
    assert_eq!(
        proxy.asked.lock().expect("lock").connections,
        1,
        "a 407 is a decision, not a blip"
    );
    assert_eq!(
        *served.lock().expect("lock"),
        0,
        "nothing reached the provider"
    );
}

#[test]
fn a_proxy_that_never_answers_ends_at_the_deadline_not_never() {
    let (target, _served) = tls_server("never reached");
    let proxy = proxy(Behaviour::Silent);
    let mut client = HttpsProvider::new(
        &format!("https://localhost:{}/v1", target.port()),
        "test-model",
        800,
    )
    .expect("client")
    .with_root_certificate_pem(&tls::fixture().cert_pem)
    .expect("root")
    .with_proxy(Some(
        Proxy::parse(&format!("http://127.0.0.1:{}", proxy.addr.port())).expect("proxy url"),
    ));
    let started = Instant::now();
    let error = client.complete(&request()).expect_err("no answer");
    assert!(matches!(error, ProviderError::Timeout), "{error:?}");
    assert!(
        started.elapsed() < Duration::from_secs(3),
        "the single overall deadline covers the tunnel too: {:?}",
        started.elapsed()
    );
}

#[test]
fn an_unreachable_proxy_is_reported_as_the_proxy() {
    // Nothing listens on this port: bind and drop to find one.
    let free = TcpListener::bind(("127.0.0.1", 0)).expect("bind");
    let port = free.local_addr().expect("addr").port();
    drop(free);
    let mut client = HttpsProvider::new("https://localhost:9/v1", "test-model", 1_500)
        .expect("client")
        .with_proxy(Some(
            Proxy::parse(&format!("http://127.0.0.1:{port}")).expect("url"),
        ));
    let error = client.complete(&request()).expect_err("no proxy");
    assert!(error.to_string().contains("the proxy"), "{error}");
}
