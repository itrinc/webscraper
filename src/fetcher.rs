#![allow(clippy::module_name_repetitions)]
use std::time::Duration;
use anyhow::Result;
use async_trait::async_trait;

#[derive(Debug, Clone)]
pub struct FetchResponse {
    pub status: u16,
    pub html: String,
}

// need trait for mockall
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait Fetcher: Send + Sync {
    async fn fetch(&self, url: &str) -> Result<FetchResponse>;
}

pub struct HttpFetcher {
    client: reqwest::Client,
}

impl HttpFetcher {
    pub fn new(timeout: u64) -> Result<Self> {
        Ok(Self { client: reqwest::Client::builder().timeout(Duration::from_secs(timeout)).user_agent("scaper/0.1").build()?})
    }
}

#[async_trait]
impl Fetcher for HttpFetcher {
    #[tracing::instrument(skip(self))]
    async fn fetch(&self, url: &str) -> Result<FetchResponse> {
        let resp = self.client.get(url).send().await?;
        let status = resp.status();
        if !status.is_success() {
            anyhow::bail!("HTTP {status} for {url}");
        }
        Ok(FetchResponse { status: status.as_u16(), html: resp.text().await?, })
    }
}