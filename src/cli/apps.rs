use anyhow::Result;

use crate::api::client::ApiClient;
use crate::auth::store::TokenStore;
use crate::tui;

pub async fn handle() -> Result<()> {
    let store = TokenStore::load()?;
    let mut client = ApiClient::new(store);
    tui::run_tui(&mut client).await
}
