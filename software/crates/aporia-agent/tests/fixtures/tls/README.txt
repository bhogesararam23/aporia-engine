TEST-ONLY fixture: self-signed localhost CA for the HTTPS contract tests. Not a secret worth protecting; never use outside tests.

macOS: Security.framework refuses this certificate during the TLS handshake with "The validity period
in the certificate exceeds the maximum allowed" (errSecCertificateValidityPeriodTooLong), because a TLS
server certificate may be valid for at most about 13 months there and this one is valid for ten years.
The tests that need a handshake with it are `#[cfg_attr(target_os = "macos", ignore)]`, with that reason,
so a macOS run reports them as ignored rather than failing. Linux (OpenSSL) and Windows (Schannel) accept
it. A fixture that macOS accepts would have to be regenerated every year or at test time; the
provider's TLS contract is exercised on the other two platforms.
