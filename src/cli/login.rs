use anyhow::Result;

use crate::auth::sso;

pub async fn handle(api: &str) -> Result<()> {
    let store = sso::login(api).await?;
    eprintln!("Successfully logged in to {}.", store.api_endpoint);
    if let Some(user) = &store.user_name {
        eprintln!("User: {}", user);
    }
    eprintln!("Token saved — you can now run other commands.");
    Ok(())
}
