use anyhow::{Context, Result};
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
use serde::de::DeserializeOwned;

use crate::auth::store::TokenStore;
use crate::api::uaa;

#[derive(Debug, Clone)]
pub struct ApiClient {
    pub http: reqwest::Client,
    pub api_endpoint: String,
    pub token_store: TokenStore,
}

impl ApiClient {
    pub fn new(token_store: TokenStore) -> Self {
        Self {
            http: reqwest::Client::new(),
            api_endpoint: token_store.api_endpoint.clone(),
            token_store,
        }
    }

    pub fn base_url(&self) -> String {
        self.api_endpoint.clone()
    }

    pub(crate) async fn ensure_token(&mut self) -> Result<()> {
        if self.token_store.is_expired() {
            let new_tokens = uaa::refresh_token(
                &self.api_endpoint,
                &self.token_store.refresh_token,
            )
            .await?;
            self.token_store.access_token = new_tokens.access_token;
            self.token_store.refresh_token = new_tokens.refresh_token;
            self.token_store.expires_at = new_tokens.expires_at;
            self.token_store.save()?;
        }
        Ok(())
    }

    pub(crate) fn auth_headers(&self) -> Result<HeaderMap> {
        let mut headers = HeaderMap::new();
        let auth_value = format!("Bearer {}", self.token_store.access_token);
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&auth_value)
                .context("invalid auth header value")?,
        );
        Ok(headers)
    }

    pub async fn get<T: DeserializeOwned>(&mut self, path: &str) -> Result<T> {
        self.ensure_token().await?;
        let url = format!("{}{}", self.api_endpoint, path);
        let resp = self
            .http
            .get(&url)
            .headers(self.auth_headers()?)
            .send()
            .await
            .context(format!("GET {} failed", url))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            anyhow::bail!("GET {} failed ({}): {}", url, status, body);
        }

        resp.json().await.context("could not parse JSON response")
    }

    pub async fn get_all_pages<T: DeserializeOwned>(
        &mut self,
        path: &str,
    ) -> Result<Vec<T>> {
        self.ensure_token().await?;
        let mut all_resources = Vec::new();
        let mut current_path = path.to_string();

        loop {
            let url = format!("{}{}", self.api_endpoint, current_path);
            let resp = self
                .http
                .get(&url)
                .headers(self.auth_headers()?)
                .send()
                .await
                .context(format!("GET {} failed", url))?;

            if !resp.status().is_success() {
                let status = resp.status();
                let body = resp.text().await.unwrap_or_default();
                anyhow::bail!("GET {} failed ({}): {}", url, status, body);
            }

            let page: crate::models::app::PaginatedResponse<T> = resp
                .json()
                .await
                .context("could not parse paginated response")?;

            let count = page.resources.len();
            all_resources.extend(page.resources);

            match page.pagination.next {
                Some(next) if count > 0 => {
                    current_path = next.href;
                    if current_path.starts_with(&self.api_endpoint) {
                        current_path = current_path[self.api_endpoint.len()..].to_string();
                    }
                }
                _ => break,
            }
        }

        Ok(all_resources)
    }

    pub async fn post<T: DeserializeOwned, B: serde::Serialize>(
        &mut self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        self.ensure_token().await?;
        let url = format!("{}{}", self.api_endpoint, path);
        let resp = self
            .http
            .post(&url)
            .headers(self.auth_headers()?)
            .json(body)
            .send()
            .await
            .context(format!("POST {} failed", url))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let resp_body = resp.text().await.unwrap_or_default();
            anyhow::bail!("POST {} failed ({}): {}", url, status, resp_body);
        }

        resp.json().await.context("could not parse JSON response")
    }

    pub async fn patch<T: DeserializeOwned, B: serde::Serialize>(
        &mut self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        self.ensure_token().await?;
        let url = format!("{}{}", self.api_endpoint, path);
        let resp = self
            .http
            .patch(&url)
            .headers(self.auth_headers()?)
            .json(body)
            .send()
            .await
            .context(format!("PATCH {} failed", url))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let resp_body = resp.text().await.unwrap_or_default();
            anyhow::bail!("PATCH {} failed ({}): {}", url, status, resp_body);
        }

        resp.json().await.context("could not parse JSON response")
    }

    pub async fn delete(&mut self, path: &str) -> Result<()> {
        self.ensure_token().await?;
        let url = format!("{}{}", self.api_endpoint, path);
        let resp = self
            .http
            .delete(&url)
            .headers(self.auth_headers()?)
            .send()
            .await
            .context(format!("DELETE {} failed", url))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            anyhow::bail!("DELETE {} failed ({}): {}", url, status, body);
        }

        Ok(())
    }

    pub async fn post_no_response<B: serde::Serialize>(
        &mut self,
        path: &str,
        body: &B,
    ) -> Result<()> {
        self.ensure_token().await?;
        let url = format!("{}{}", self.api_endpoint, path);
        let resp = self
            .http
            .post(&url)
            .headers(self.auth_headers()?)
            .json(body)
            .send()
            .await
            .context(format!("POST {} failed", url))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let resp_body = resp.text().await.unwrap_or_default();
            anyhow::bail!("POST {} failed ({}): {}", url, status, resp_body);
        }

        Ok(())
    }
}
