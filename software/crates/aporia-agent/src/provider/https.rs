//! An OpenAI-compatible endpoint over HTTPS, on a maintained TLS client.
//!
//! TLS is `native-tls`: the platform's own implementation and trust store (schannel on Windows,
//! Security Framework on macOS, OpenSSL on Linux). A custom root certificate can be added for an
//! enterprise proxy or a test server; nothing disables verification. An HTTP proxy named by
//! `HTTPS_PROXY` is tunnelled through with `CONNECT` before the handshake (see [`super::proxy`]).
//!
//! Credentials: the key is read from an environment variable the user names, never from argv,
//! and it never appears in `describe`, in an error message, or in any record. An error body that
//! echoes the key back is redacted before it is shown. Retries are bounded (three attempts) and
//! only for failures where trying again is honest: a connection that never answered, a timeout,
//! or a 429/5xx status. A 4xx refusal is not retried.

use super::proxy::Proxy;
use super::wire::{self, Endpoint};
use super::{ModelProvider, ModelRequest, ModelResponse, ProviderError, Watch};
use native_tls::{Certificate, TlsConnector};
use std::time::{Duration, Instant};

/// The total attempts one request may make, including the first.
const MAX_ATTEMPTS: u32 = 3;
/// The base backoff between attempts; attempt n waits n times this.
const BACKOFF_MS: u64 = 200;

/// A client for an OpenAI-compatible chat-completions endpoint over TLS.
pub struct HttpsProvider {
    host: String,
    port: u16,
    path: String,
    model: String,
    timeout: Duration,
    label: String,
    /// Whether to ask for the reply as it is written; off once the server has refused that.
    streams: bool,
    api_key: Option<String>,
    connector: TlsConnector,
    proxy: Option<Proxy>,
}

// The key is a credential: the debug form names the endpoint and says whether auth is present,
// never the key itself. The connector and label are omitted for the same reason the engine's
// debug form omits its internals: this is for a person reading a log line.
#[allow(clippy::missing_fields_in_debug)]
impl std::fmt::Debug for HttpsProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HttpsProvider")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("path", &self.path)
            .field("model", &self.model)
            .field("has_api_key", &self.api_key.is_some())
            .field("proxy", &self.proxy)
            .finish()
    }
}

impl HttpsProvider {
    /// `base` is `https://host[:port]/v1`; `/chat/completions` is appended unless already present.
    /// Verification uses the platform trust store.
    pub fn new(base: &str, model: &str, timeout_ms: u64) -> Result<Self, ProviderError> {
        if model.trim().is_empty() {
            return Err(ProviderError::Malformed(
                "the HTTPS provider needs a model name".to_string(),
            ));
        }
        if !base.starts_with("https://") {
            return Err(ProviderError::Malformed(
                "the TLS provider needs an https:// endpoint; plain HTTP has its own provider"
                    .to_string(),
            ));
        }
        let Endpoint {
            host, port, path, ..
        } = wire::parse_base(base)?;
        let connector = TlsConnector::new()
            .map_err(|error| ProviderError::Unreachable(format!("TLS init: {error}")))?;
        let timeout = Duration::from_millis(timeout_ms.max(1));
        // `HTTPS_PROXY` / `NO_PROXY`, as `curl` reads them. A malformed variable is a refusal here,
        // not a silent direct connection that a proxy-only network would time out on.
        let proxy = Proxy::from_env(&host)?;
        let label = Self::label(&host, port, &path, model, timeout, proxy.as_ref());
        Ok(Self {
            host,
            port,
            path,
            model: model.to_string(),
            timeout,
            label,
            streams: true,
            api_key: None,
            connector,
            proxy,
        })
    }

    fn label(
        host: &str,
        port: u16,
        path: &str,
        model: &str,
        timeout: Duration,
        proxy: Option<&Proxy>,
    ) -> String {
        // The record names the proxy's address, because a run that went through one is not the same
        // observation as one that did not; it never names the proxy's credentials.
        let via = proxy.map_or_else(String::new, |p| format!(" via proxy {}", p.address()));
        format!(
            "openai-compatible https://{host}:{port}{path} model {model} (timeout {} ms){via}",
            timeout.as_millis()
        )
    }

    /// Use this proxy, or none, instead of what the environment named. An explicit choice is used
    /// for every request, loopback included.
    #[must_use]
    pub fn with_proxy(mut self, proxy: Option<Proxy>) -> Self {
        self.label = Self::label(
            &self.host,
            self.port,
            &self.path,
            &self.model,
            self.timeout,
            proxy.as_ref(),
        );
        self.proxy = proxy;
        self
    }

    /// Read the bearer key from the named environment variable. A named-but-unset variable is
    /// a refusal at construction, not a silent unauthenticated request.
    pub fn with_api_key_env(self, variable: &str) -> Result<Self, ProviderError> {
        let value = std::env::var(variable).map_err(|_| {
            ProviderError::Malformed(format!(
                "the environment variable `{variable}` does not hold an API key"
            ))
        })?;
        self.with_api_key(value).map_err(|_| {
            ProviderError::Malformed(format!("the API key in `{variable}` is unusable"))
        })
    }

    /// Set the bearer key directly, for a caller that obtained it from a secret store. The key
    /// is validated, never logged, and redacted from anything the endpoint echoes back.
    pub fn with_api_key(mut self, value: String) -> Result<Self, ProviderError> {
        if value.trim().is_empty() {
            return Err(ProviderError::Malformed("the API key is empty".to_string()));
        }
        if value.contains('\r') || value.contains('\n') {
            return Err(ProviderError::Malformed(
                "the API key contains a newline".to_string(),
            ));
        }
        self.api_key = Some(value);
        Ok(self)
    }

    /// Add a root certificate (PEM) to the trust store, for an enterprise CA or a test server.
    /// Verification stays on; this widens trust, it does not disable it.
    pub fn with_root_certificate_pem(mut self, pem: &[u8]) -> Result<Self, ProviderError> {
        let certificate = Certificate::from_pem(pem)
            .map_err(|error| ProviderError::Malformed(format!("the root certificate: {error}")))?;
        let mut builder = TlsConnector::builder();
        builder.add_root_certificate(certificate);
        self.connector = builder
            .build()
            .map_err(|error| ProviderError::Unreachable(format!("TLS init: {error}")))?;
        Ok(self)
    }

    /// Open the TCP connection and finish the TLS handshake, all within `deadline`.
    fn connect(
        &self,
        deadline: Instant,
    ) -> Result<native_tls::TlsStream<wire::Deadlined>, ProviderError> {
        let stream = match &self.proxy {
            Some(proxy) => proxy.tunnel(&self.host, self.port, deadline)?,
            None => wire::connect(&self.host, self.port, deadline)?,
        };
        self.connector
            .connect(&self.host, stream)
            .map_err(|error| ProviderError::Unreachable(format!("TLS handshake: {error}")))
    }

    fn authorization(&self) -> Vec<(String, String)> {
        self.api_key
            .as_ref()
            .map(|key| vec![("Authorization".to_string(), format!("Bearer {key}"))])
            .unwrap_or_default()
    }

    /// The models the endpoint says it has.
    ///
    /// # Errors
    /// The endpoint did not answer, refused, or answered something that is not a model list.
    pub fn models(&self) -> Result<Vec<String>, ProviderError> {
        self.connect(Instant::now() + self.timeout)
            .and_then(|mut stream| {
                wire::list_models(
                    &mut stream,
                    &self.host,
                    self.port,
                    &self.path,
                    &self.authorization(),
                )
            })
            .map_err(|error| self.redact_error(error))
    }

    /// Whether trying again is honest: the request never got an answer, or the server asked
    /// for patience. A 4xx refusal (other than 429) is a decision, not a transient failure.
    fn retryable(error: &ProviderError) -> bool {
        match error {
            ProviderError::Unreachable(_) | ProviderError::Timeout => true,
            ProviderError::Status(code, _) => {
                matches!(code, 429 | 500 | 502 | 503 | 504)
            }
            _ => false,
        }
    }

    /// Send one body until it is answered, refused for good, or out of time.
    fn attempts(
        &self,
        body: &str,
        deadline: Instant,
        watch: &mut Watch<'_>,
    ) -> Result<ModelResponse, ProviderError> {
        let headers = self.authorization();
        let mut attempt = 0;
        loop {
            attempt += 1;
            let result = self.connect(deadline).and_then(|mut stream| {
                wire::chat(
                    &mut stream,
                    (&self.host, self.port),
                    &self.path,
                    body,
                    &headers,
                    watch,
                )
            });
            let error = match result {
                Ok(response) => return Ok(response),
                Err(error) => self.redact_error(error),
            };
            let backoff = Duration::from_millis(BACKOFF_MS * u64::from(attempt));
            if attempt >= MAX_ATTEMPTS
                || !Self::retryable(&error)
                || Instant::now() + backoff >= deadline
            {
                return Err(error);
            }
            std::thread::sleep(backoff);
        }
    }

    /// Remove the key from anything the endpoint echoed back.
    fn redact(&self, text: String) -> String {
        match &self.api_key {
            Some(key) => text.replace(key.as_str(), "[redacted]"),
            None => text,
        }
    }

    fn redact_error(&self, error: ProviderError) -> ProviderError {
        match error {
            ProviderError::Status(code, body) => ProviderError::Status(code, self.redact(body)),
            ProviderError::Malformed(reason) => ProviderError::Malformed(self.redact(reason)),
            ProviderError::Stream(reason) => ProviderError::Stream(self.redact(reason)),
            ProviderError::Unreachable(reason) => ProviderError::Unreachable(self.redact(reason)),
            ProviderError::Limit(reason) => ProviderError::Limit(self.redact(reason)),
            other => other,
        }
    }
}

impl ModelProvider for HttpsProvider {
    fn complete(&mut self, request: &ModelRequest) -> Result<ModelResponse, ProviderError> {
        self.complete_watched(request, &mut |_, _| {})
    }

    fn complete_watched(
        &mut self,
        request: &ModelRequest,
        watch: &mut Watch<'_>,
    ) -> Result<ModelResponse, ProviderError> {
        // One deadline for the whole call, retries included: the time a request is allowed is the
        // time the person configured, not that multiplied by the number of attempts.
        let deadline = Instant::now() + self.timeout;
        let mut streams = self.streams;
        let answer = wire::ask(&self.model, request, &mut streams, |body| {
            self.attempts(body, deadline, watch)
        });
        self.streams = streams;
        answer
    }

    fn describe(&self) -> String {
        // The label never carries the key; it says only whether authorization is configured.
        if self.api_key.is_some() {
            format!("{} (bearer auth from environment)", self.label)
        } else {
            self.label.clone()
        }
    }
}
