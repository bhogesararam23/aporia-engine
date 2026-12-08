//! The TLS test certificate, shared by the HTTPS contract tests of `aporia-agent` and `aporia-cli`.
//!
//! Normally this is the committed self-signed localhost certificate under `fixtures/tls`. macOS
//! refuses a TLS server certificate valid for ten years ("The validity period in the certificate
//! exceeds the maximum allowed"), so there -- and wherever `APORIA_TEST_GENERATE_TLS=1` forces it,
//! which is how the generation path is exercised on Linux -- a 30-day certificate for `localhost` is
//! generated once per test process with the system `openssl` command. If that command is missing the
//! tests fail with the reason rather than being skipped: a silent skip would be a gate that passes by
//! not running.
//!
//! Included with `#[path]` from each test crate, so unused helpers are expected in each.
#![allow(dead_code)]

use native_tls::Identity;
use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

/// The certificate a test server presents and a test client trusts as a root.
pub struct Fixture {
    pub cert_pem: Vec<u8>,
    pub key_pkcs8_pem: Vec<u8>,
    /// A file holding `cert_pem`, for the command line's `--ca-file`.
    pub cert_path: PathBuf,
}

pub fn fixture() -> &'static Fixture {
    static FIXTURE: OnceLock<Fixture> = OnceLock::new();
    FIXTURE.get_or_init(|| {
        if cfg!(target_os = "macos") || std::env::var_os("APORIA_TEST_GENERATE_TLS").is_some() {
            generate()
        } else {
            committed()
        }
    })
}

fn committed() -> Fixture {
    Fixture {
        cert_pem: include_bytes!("../fixtures/tls/cert.pem").to_vec(),
        key_pkcs8_pem: include_bytes!("../fixtures/tls/key-pkcs8.pem").to_vec(),
        cert_path: PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../aporia-agent/tests/fixtures/tls/cert.pem"),
    }
}

fn openssl(args: &[&str], dir: &std::path::Path) {
    let output = Command::new("openssl")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap_or_else(|error| {
            panic!("the TLS tests need the `openssl` command to make a certificate here: {error}")
        });
    assert!(
        output.status.success(),
        "openssl {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn generate() -> Fixture {
    let dir = std::env::temp_dir().join(format!("aporia-tls-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir for the generated certificate");
    // A self-signed certificate that is its own trust anchor, as the committed one is, with the
    // extensions Apple's TLS evaluation expects of a server certificate.
    std::fs::write(
        dir.join("req.cnf"),
        "[req]\ndistinguished_name = dn\nx509_extensions = ext\nprompt = no\n\
         [dn]\nCN = localhost\n\
         [ext]\nbasicConstraints = critical, CA:TRUE\n\
         keyUsage = critical, digitalSignature, keyEncipherment, keyCertSign\n\
         extendedKeyUsage = serverAuth\n\
         subjectAltName = DNS:localhost, IP:127.0.0.1\n",
    )
    .expect("openssl config");
    openssl(
        &[
            "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "30", "-config", "req.cnf",
            "-keyout", "key.pem", "-out", "cert.pem",
        ],
        &dir,
    );
    // `Identity::from_pkcs8` wants PKCS#8; older OpenSSL and LibreSSL write the traditional form.
    openssl(
        &[
            "pkcs8", "-topk8", "-nocrypt", "-in", "key.pem", "-out", "key8.pem",
        ],
        &dir,
    );
    Fixture {
        cert_pem: std::fs::read(dir.join("cert.pem")).expect("generated certificate"),
        key_pkcs8_pem: std::fs::read(dir.join("key8.pem")).expect("generated key"),
        cert_path: dir.join("cert.pem"),
    }
}

/// The identity a test server presents.
pub fn identity() -> Identity {
    #[cfg(windows)]
    {
        Identity::from_pkcs12(include_bytes!("../fixtures/tls/identity.pfx"), "test")
            .expect("test identity (pkcs12)")
    }
    #[cfg(not(windows))]
    {
        let fixture = fixture();
        Identity::from_pkcs8(&fixture.cert_pem, &fixture.key_pkcs8_pem)
            .expect("test identity (pkcs8)")
    }
}
