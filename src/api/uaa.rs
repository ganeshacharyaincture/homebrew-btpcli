use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct TokenRefreshResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in: i64,
}

#[derive(Debug, Deserialize)]
pub struct UserInfo {
    pub user_name: String,
    pub user_id: Option<String>,
}

pub async fn refresh_token(
    api_endpoint: &str,
    refresh_token: &str,
) -> Result<TokenStoreLike> {
    let client = reqwest::Client::new();
    let params = [
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh_token),
        ("client_id", "cf"),
    ];

    let resp = client
        .post(format!("{}/oauth/token", api_endpoint))
        .form(&params)
        .send()
        .await
        .context("token refresh request failed")?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        anyhow::bail!("token refresh failed ({}): {}", status, body);
    }

    let token: TokenRefreshResponse = resp
        .json()
        .await
        .context("could not parse token refresh response")?;

    let now = chrono::Utc::now().timestamp();

    Ok(TokenStoreLike {
        access_token: token.access_token,
        refresh_token: token.refresh_token,
        expires_at: now + token.expires_in,
    })
}

pub async fn get_user_info(
    api_endpoint: &str,
    access_token: &str,
) -> Result<UserInfo> {
    let client = reqwest::Client::new();
    let resp = client
        .get(format!("{}/userinfo", api_endpoint))
        .bearer_auth(access_token)
        .send()
        .await
        .context("userinfo request failed")?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        anyhow::bail!("userinfo request failed ({}): {}", status, body);
    }

    resp.json().await.context("could not parse userinfo response")
}

// Simplified token store for refresh responses
// (avoid circular dependency with auth::store::TokenStore)
pub struct TokenStoreLike {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
}
