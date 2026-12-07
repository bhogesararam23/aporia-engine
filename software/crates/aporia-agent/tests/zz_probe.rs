//! THROWAWAY diagnostic (not to be merged): report the real TLS handshake error per variant.
use native_tls::{Certificate, Identity, TlsAcceptor, TlsConnector};
use std::net::TcpListener;
use std::io::{Read, Write};

#[test]
fn probe() {
    let identity = Identity::from_pkcs8(
        include_bytes!("fixtures/tls/cert.pem"),
        include_bytes!("fixtures/tls/key-pkcs8.pem"),
    );
    let mut report = String::new();
    report.push_str(&format!("identity: {:?}\n", identity.as_ref().map(|_| "ok")));
    let identity = identity.expect("identity");
    let listener = TcpListener::bind(("localhost", 0)).expect("bind");
    let addr = listener.local_addr().expect("addr");
    report.push_str(&format!("bound {addr}\n"));
    let acceptor = TlsAcceptor::new(identity).expect("acceptor");
    let server = std::thread::spawn(move || {
        let mut log = Vec::new();
        for _ in 0..5 {
            match listener.accept() {
                Ok((stream, _)) => match acceptor.accept(stream) {
                    Ok(mut s) => {
                        let mut b = [0u8; 64];
                        let _ = s.read(&mut b);
                        let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
                        log.push("server: handshake ok".to_string());
                    }
                    Err(e) => log.push(format!("server: handshake error: {e}")),
                },
                Err(e) => log.push(format!("server: accept error: {e}")),
            }
        }
        log
    });
    let cert = Certificate::from_pem(include_bytes!("fixtures/tls/cert.pem")).expect("cert");
    let port = addr.port();
    let variants: [(&str, &str, bool, bool); 5] = [
        ("localhost, root added", "localhost", false, false),
        ("127.0.0.1, root added", "127.0.0.1", false, false),
        ("localhost, hostnames ignored", "localhost", true, false),
        ("localhost, certs ignored (DIAGNOSTIC ONLY)", "localhost", true, true),
        ("localhost, root added (again)", "localhost", false, false),
    ];
    for (label, domain, bad_host, bad_cert) in variants {
        let mut b = TlsConnector::builder();
        b.add_root_certificate(cert.clone());
        b.danger_accept_invalid_hostnames(bad_host);
        b.danger_accept_invalid_certs(bad_cert);
        let connector = b.build().expect("connector");
        let outcome = match std::net::TcpStream::connect(("127.0.0.1", port))
            .or_else(|_| std::net::TcpStream::connect(("::1", port)))
        {
            Ok(tcp) => match connector.connect(domain, tcp) {
                Ok(_) => "handshake ok".to_string(),
                Err(e) => format!("handshake error: {e:?}"),
            },
            Err(e) => format!("tcp error: {e}"),
        };
        report.push_str(&format!("{label}: {outcome}\n"));
    }
    let log = server.join().expect("server");
    report.push_str(&format!("{log:#?}\n"));
    panic!("PROBE REPORT\n{report}");
}
