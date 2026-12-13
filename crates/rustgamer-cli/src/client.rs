//! Platform API'siyle konuşan HTTP istemcisi.
//!
//! Üretim davranışları: bağlantı/istek zaman aşımı, geçici hatalarda
//! üstel geri çekilmeyle yeniden deneme, `User-Agent` ve hata sınıflandırma.

use crate::error::CliError;
use reqwest::StatusCode;
use reqwest::blocking::{Client as HttpClient, RequestBuilder, Response};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::time::Duration;

/// API istemcisi.
pub struct ApiClient {
    base: String,
    token: String,
    http: HttpClient,
    retries: u32,
}

impl ApiClient {
    /// Yeni istemci oluşturur.
    ///
    /// `timeout` toplam istek süresi, `retries` geçici hatalarda deneme sayısı.
    pub fn new(base: &str, token: &str, timeout: Duration, retries: u32) -> Result<Self, CliError> {
        let http = HttpClient::builder()
            .timeout(timeout)
            .connect_timeout(Duration::from_secs(10))
            .user_agent(concat!("rustgamer-cli/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|err| CliError::Network(format!("HTTP istemcisi kurulamadı: {err}")))?;

        Ok(Self {
            base: base.trim_end_matches('/').to_string(),
            token: token.to_string(),
            http,
            retries,
        })
    }

    /// İstek adresi.
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base, path)
    }

    /// GET isteği.
    pub fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, CliError> {
        let url = self.url(path);
        let response = self.send_with_retry(|| self.http.get(&url).bearer_auth(&self.token))?;
        decode(response, &url)
    }

    /// POST isteği (JSON gövde).
    pub fn post<B: Serialize, T: DeserializeOwned>(&self, path: &str, body: &B) -> Result<T, CliError> {
        let url = self.url(path);
        let response = self.send_with_retry(|| {
            self.http
                .post(&url)
                .bearer_auth(&self.token)
                .header("Content-Type", "application/json")
                .json(body)
        })?;
        decode(response, &url)
    }

    /// Geçici hatalarda üstel geri çekilmeyle tekrar dener.
    fn send_with_retry(
        &self,
        build: impl Fn() -> RequestBuilder,
    ) -> Result<Response, CliError> {
        let attempts = self.retries.saturating_add(1);
        let mut last_error = String::new();

        for attempt in 0..attempts {
            match build().send() {
                Ok(response) => {
                    let status = response.status();
                    let retryable = status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS;
                    if retryable && attempt + 1 < attempts {
                        backoff(attempt);
                        continue;
                    }
                    if retryable {
                        return Err(CliError::Server(format!(
                            "sunucu {} kodu döndürdü",
                            status.as_u16()
                        )));
                    }
                    return Ok(response);
                }
                Err(err) => {
                    let retryable = err.is_connect() || err.is_timeout() || err.is_request();
                    last_error = describe(&err);
                    if retryable && attempt + 1 < attempts {
                        backoff(attempt);
                        continue;
                    }
                    return Err(CliError::Network(last_error));
                }
            }
        }

        Err(CliError::Network(if last_error.is_empty() {
            "sunucuya ulaşılamadı".to_string()
        } else {
            last_error
        }))
    }
}

/// Denemeler arası bekleme (300ms, 600ms, 1200ms...).
fn backoff(attempt: u32) {
    let millis = 300u64.saturating_mul(2u64.saturating_pow(attempt.min(4)));
    std::thread::sleep(Duration::from_millis(millis));
}

/// Ağ hatasını okunur bir cümleye çevirir.
fn describe(err: &reqwest::Error) -> String {
    if err.is_timeout() {
        "sunucu zaman aşımına uğradı".to_string()
    } else if err.is_connect() {
        "sunucuya ulaşılamadı (bağlantı reddedildi)".to_string()
    } else {
        format!("istek başarısız: {err}")
    }
}

/// Yanıtı çözer; hata durumlarında uygun hata tipine çevirir.
fn decode<T: DeserializeOwned>(response: Response, url: &str) -> Result<T, CliError> {
    let status = response.status();
    let body = response
        .text()
        .map_err(|err| CliError::Network(format!("{url} yanıtı okunamadı: {err}")))?;

    if !status.is_success() {
        let message = serde_json::from_str::<serde_json::Value>(&body)
            .ok()
            .and_then(|value| {
                value
                    .get("error")
                    .and_then(|e| e.as_str())
                    .map(|s| s.to_string())
            })
            .unwrap_or_else(|| body.trim().to_string());

        return Err(match status {
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                CliError::Auth(format!("{url} -> {}: {message}", status.as_u16()))
            }
            StatusCode::NOT_FOUND => {
                CliError::NotFound(format!("{url} -> {}: {message}", status.as_u16()))
            }
            _ if status.is_server_error() => {
                CliError::Server(format!("{url} -> {}: {message}", status.as_u16()))
            }
            _ => CliError::Other(format!("{url} -> {}: {message}", status.as_u16())),
        });
    }

    serde_json::from_str(&body)
        .map_err(|err| CliError::Other(format!("{url} yanıtı çözümlenemedi: {err}")))
}
