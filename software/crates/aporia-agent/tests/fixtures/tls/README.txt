TEST-ONLY fixture: self-signed localhost CA for the HTTPS contract tests. Not a secret worth protecting; never use outside tests.

macOS: Security.framework refuses this certificate during the TLS handshake with "The validity period
in the certificate exceeds the maximum allowed" (errSecCertificateValidityPeriodTooLong), because a TLS
server certificate may be valid for at most about 13 months there and this one is valid for ten years.
So on macOS the tests do not use it: `../common/tls.rs` generates a 30-day certificate for localhost with
the system `openssl` command (once per test process) and the tests run against that. Set
APORIA_TEST_GENERATE_TLS=1 to force the generated certificate on any platform. Linux (OpenSSL) and Windows
(Schannel) accept this committed one.
