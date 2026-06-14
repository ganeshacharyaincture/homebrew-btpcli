use anyhow::{Context, Result};
use rand::Rng;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio::sync::oneshot;

use crate::auth::store::TokenStore;

fn generate_pkce() -> (String, String) {
    let mut rng = rand::thread_rng();
    let bytes: [u8; 32] = rng.gen();
    let code_verifier = base64::Engine::encode(
        &base64::engine::general_purpose::URL_SAFE_NO_PAD,
        bytes,
    );
    let mut hasher = Sha256::new();
    hasher.update(code_verifier.as_bytes());
    let hash = hasher.finalize();
    let code_challenge = base64::Engine::encode(
        &base64::engine::general_purpose::URL_SAFE_NO_PAD,
        hash,
    );
    (code_verifier, code_challenge)
}

fn generate_state() -> String {
    let mut rng = rand::thread_rng();
    let bytes: [u8; 16] = rng.gen();
    hex::encode(bytes)
}

#[derive(Debug, serde::Deserialize)]
struct TokenResponse {
    access_token: String,
    refresh_token: String,
    token_type: String,
    expires_in: i64,
    scope: Option<String>,
}

pub async fn login(api_endpoint: &str) -> Result<TokenStore> {
    let api_endpoint = api_endpoint.trim_end_matches('/').to_string();
    let (code_verifier, code_challenge) = generate_pkce();
    let state = generate_state();

    // find a free port
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .context("could not bind local callback server")?;
    let port = listener.local_addr()?.port();
    let redirect_uri = format!("http://127.0.0.1:{}", port);

    let auth_url = format!(
        "{}/oauth/authorize?response_type=code&client_id=cf&redirect_uri={}&code_challenge={}&code_challenge_method=S256&state={}",
        api_endpoint,
        urlencoding::encode(&redirect_uri),
        urlencoding::encode(&code_challenge),
        urlencoding::encode(&state)
    );

    eprintln!("Opening browser for SSO authentication...");
    eprintln!("If the browser does not open, navigate to:");
    eprintln!("  {}", auth_url);

    open::that(&auth_url).context("could not open browser")?;

    let (tx, rx) = oneshot::channel();
    let expected_state = state.clone();
    let endpoint = api_endpoint.clone();
    let cv = code_verifier.clone();
    let ru = redirect_uri.clone();

    tokio::spawn(async move {
        let _ = handle_callback(listener, expected_state, tx).await;
    });

    let (code, returned_state) = rx.await.context("SSO callback never received")?;

    if returned_state != state {
        anyhow::bail!("OAuth state mismatch — possible CSRF attack. Aborting.");
    }

    let token = exchange_code(&endpoint, &code, &cv, &ru).await?;

    let store = TokenStore {
        api_endpoint: endpoint.clone(),
        access_token: token.access_token,
        refresh_token: token.refresh_token,
        token_type: token.token_type,
        expires_at: chrono::Utc::now().timestamp() + token.expires_in,
        user_name: None,
        org_name: None,
        space_name: None,
        org_guid: None,
        space_guid: None,
    };

    store.save()?;
    Ok(store)
}

async fn handle_callback(
    listener: TcpListener,
    expected_state: String,
    tx: oneshot::Sender<(String, String)>,
) -> Result<()> {
    loop {
        let (stream, _) = listener.accept().await?;
        let (reader, mut writer) = stream.into_split();
        let mut buf_reader = BufReader::new(reader);
        let mut request_line = String::new();
        buf_reader.read_line(&mut request_line).await?;

        let parts: Vec<&str> = request_line.split_whitespace().collect();
        if parts.len() < 2 {
            continue;
        }

        let path = parts[1];
        if let Some(query_start) = path.find('?') {
            let query = &path[query_start + 1..];
            let params: std::collections::HashMap<String, String> =
                url::form_urlencoded::parse(query.as_bytes())
                    .into_owned()
                    .collect();

            let state = params
                .get("state")
                .cloned()
                .unwrap_or_default();

            if state != expected_state {
                let response = "HTTP/1.1 400 Bad Request\r\nContent-Type: text/html\r\n\r\n<html><body><h1>State mismatch — authentication failed</h1></body></html>";
                let _ = writer.write_all(response.as_bytes()).await;
                let _ = writer.flush().await;
                let _ = tx.send((String::new(), state));
                return Ok(());
            }

            if let Some(code) = params.get("code").cloned() {
                let response = "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\n\r\n<html><body><h1>Authentication successful!</h1><p>You may close this window and return to the terminal.</p></body></html>";
                let _ = writer.write_all(response.as_bytes()).await;
                let _ = writer.flush().await;
                let _ = tx.send((code, state));
                return Ok(());
            }

            if let Some(error) = params.get("error") {
                let desc = params
                    .get("error_description")
                    .cloned()
                    .unwrap_or_default();
                let response = format!(
                    "HTTP/1.1 400 Bad Request\r\nContent-Type: text/html\r\n\r\n<html><body><h1>Authentication failed</h1><p>Error: {}</p><p>{}</p></body></html>",
                    error, desc
                );
                let _ = writer.write_all(response.as_bytes()).await;
                let _ = writer.flush().await;
                let _ = tx.send((String::new(), state));
                return Ok(());
            }
        }

        let response = "HTTP/1.1 404 Not Found\r\nContent-Type: text/plain\r\n\r\nNot Found";
        let _ = writer.write_all(response.as_bytes()).await;
        let _ = writer.flush().await;
    }
}

async fn exchange_code(
    api_endpoint: &str,
    code: &str,
    code_verifier: &str,
    redirect_uri: &str,
) -> Result<TokenResponse> {
    let client = reqwest::Client::new();
    let params = [
        ("grant_type", "authorization_code"),
        ("code", code),
        ("redirect_uri", redirect_uri),
        ("client_id", "cf"),
        ("code_verifier", code_verifier),
    ];

    let resp = client
        .post(format!("{}/oauth/token", api_endpoint))
        .form(&params)
        .send()
        .await
        .context("token exchange request failed")?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        anyhow::bail!("token exchange failed ({}): {}", status, body);
    }

    let token: TokenResponse = resp
        .json()
        .await
        .context("could not parse token response")?;

    Ok(token)
}
