//! Which provider a command line names, and how to open it.
//!
//! `aporia agent`, `agent resume` and `investigate` all take `--provider`, `--model`,
//! `--api-key-env` and `--ca-file`. They used to parse and open them each their own way, and the
//! copies drifted: one command could not reach HTTPS at all. The rules live here once.

use super::ModelProvider;
use super::http::HttpProvider;
use super::https::HttpsProvider;
use super::scripted::ScriptedProvider;
use std::path::{Path, PathBuf};

/// The provider a `--provider` value names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProviderSpec {
    /// A committed transcript: `scripted:<path>`.
    Scripted(PathBuf),
    /// A local OpenAI-compatible endpoint: `http://host:port/v1`.
    Http(String),
    /// The same shape over TLS: `https://host/v1`.
    Https(String),
}

impl ProviderSpec {
    /// Read a `--provider` value.
    ///
    /// # Errors
    /// One readable sentence when the value names no provider.
    pub fn parse(text: &str) -> Result<Self, String> {
        if let Some(path) = text.strip_prefix("scripted:") {
            if path.is_empty() {
                return Err("--provider scripted: needs a transcript path".to_string());
            }
            return Ok(Self::Scripted(PathBuf::from(path)));
        }
        if text.starts_with("http://") {
            return Ok(Self::Http(text.to_string()));
        }
        if text.starts_with("https://") {
            return Ok(Self::Https(text.to_string()));
        }
        Err("--provider must be `scripted:<path>` or an http(s) URL".to_string())
    }

    /// Check the flags that go with this provider against each other.
    ///
    /// # Errors
    /// A missing `--model` for a network provider, or a flag the provider does not use.
    pub fn check_flags(
        &self,
        model: Option<&str>,
        api_key_env: Option<&str>,
        ca_file: Option<&Path>,
    ) -> Result<(), String> {
        let network = !matches!(self, Self::Scripted(_));
        if !network && model.is_some() {
            return Err("--model is only used by an HTTP(S) provider".to_string());
        }
        if network && model.is_none() {
            return Err("an HTTP(S) provider needs --model NAME; `aporia doctor --provider URL` lists what the server has".to_string());
        }
        if api_key_env.is_some() && !matches!(self, Self::Https(_)) {
            return Err("--api-key-env is only used by an HTTPS provider".to_string());
        }
        if ca_file.is_some() && !matches!(self, Self::Https(_)) {
            return Err("--ca-file is only used by an HTTPS provider".to_string());
        }
        Ok(())
    }

    /// Open the provider. The API key is read from the named environment variable here and goes
    /// nowhere else: it is in no record, no error message and no argument list.
    ///
    /// # Errors
    /// The provider's own refusal, spelled as one sentence.
    pub fn open(
        &self,
        model: Option<&str>,
        api_key_env: Option<&str>,
        ca_file: Option<&Path>,
        timeout_ms: u64,
    ) -> Result<Box<dyn ModelProvider>, String> {
        match self {
            Self::Scripted(path) => Ok(Box::new(
                ScriptedProvider::load(path).map_err(|error| error.to_string())?,
            )),
            Self::Http(base) => {
                let model =
                    model.ok_or_else(|| "an HTTP provider needs --model NAME".to_string())?;
                Ok(Box::new(
                    HttpProvider::new(base, model, timeout_ms)
                        .map_err(|error| error.to_string())?,
                ))
            }
            Self::Https(base) => {
                let model =
                    model.ok_or_else(|| "an HTTPS provider needs --model NAME".to_string())?;
                Ok(Box::new(open_https(
                    base,
                    model,
                    api_key_env,
                    ca_file,
                    timeout_ms,
                )?))
            }
        }
    }

    /// The models the endpoint says it has; none for a transcript.
    ///
    /// # Errors
    /// The endpoint's refusal, or why it could not be asked, as one sentence.
    pub fn models(
        &self,
        api_key_env: Option<&str>,
        ca_file: Option<&Path>,
        timeout_ms: u64,
    ) -> Result<Vec<String>, String> {
        // The list does not depend on a model, and opening an endpoint wants the name of one.
        const ANY: &str = "any";
        match self {
            Self::Scripted(_) => Ok(Vec::new()),
            Self::Http(base) => HttpProvider::new(base, ANY, timeout_ms)
                .and_then(|provider| provider.models())
                .map_err(|error| error.to_string()),
            Self::Https(base) => open_https(base, ANY, api_key_env, ca_file, timeout_ms)?
                .models()
                .map_err(|error| error.to_string()),
        }
    }
}

fn open_https(
    base: &str,
    model: &str,
    api_key_env: Option<&str>,
    ca_file: Option<&Path>,
    timeout_ms: u64,
) -> Result<HttpsProvider, String> {
    let mut provider =
        HttpsProvider::new(base, model, timeout_ms).map_err(|error| error.to_string())?;
    if let Some(variable) = api_key_env {
        provider = provider
            .with_api_key_env(variable)
            .map_err(|error| error.to_string())?;
    }
    if let Some(path) = ca_file {
        let pem = std::fs::read(path)
            .map_err(|error| format!("cannot read --ca-file {}: {error}", path.display()))?;
        provider = provider
            .with_root_certificate_pem(&pem)
            .map_err(|error| error.to_string())?;
    }
    Ok(provider)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_kinds_of_value_are_told_apart() {
        assert_eq!(
            ProviderSpec::parse("scripted:t.json"),
            Ok(ProviderSpec::Scripted(PathBuf::from("t.json")))
        );
        assert!(matches!(
            ProviderSpec::parse("http://127.0.0.1:1/v1"),
            Ok(ProviderSpec::Http(_))
        ));
        assert!(matches!(
            ProviderSpec::parse("https://example.test/v1"),
            Ok(ProviderSpec::Https(_))
        ));
        assert!(ProviderSpec::parse("scripted:").is_err());
        assert!(ProviderSpec::parse("ftp://x").is_err());
    }

    #[test]
    fn flags_that_the_provider_does_not_use_are_refused() {
        let scripted = ProviderSpec::Scripted(PathBuf::from("t.json"));
        let http = ProviderSpec::Http("http://127.0.0.1:1/v1".into());
        let https = ProviderSpec::Https("https://example.test/v1".into());
        assert!(scripted.check_flags(None, None, None).is_ok());
        assert!(scripted.check_flags(Some("m"), None, None).is_err());
        assert!(http.check_flags(None, None, None).is_err());
        assert!(http.check_flags(Some("m"), None, None).is_ok());
        assert!(http.check_flags(Some("m"), Some("KEY"), None).is_err());
        assert!(
            http.check_flags(Some("m"), None, Some(Path::new("ca.pem")))
                .is_err()
        );
        assert!(
            https
                .check_flags(Some("m"), Some("KEY"), Some(Path::new("ca.pem")))
                .is_ok()
        );
    }
}
