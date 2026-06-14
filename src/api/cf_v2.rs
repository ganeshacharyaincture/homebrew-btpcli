use anyhow::Result;

use crate::api::client::ApiClient;
use crate::models::app::Route;
use crate::models::service::{ServiceBinding, ServiceInstance};

impl ApiClient {
    pub async fn list_service_instances(&mut self) -> Result<Vec<ServiceInstance>> {
        self.get_all_pages("/v2/service_instances").await
    }

    pub async fn list_service_bindings(
        &mut self,
        app_guid: &str,
    ) -> Result<Vec<ServiceBinding>> {
        self.get_all_pages(&format!(
            "/v2/service_bindings?q=app_guid:{}",
            app_guid
        ))
        .await
    }

    pub async fn list_app_routes(&mut self, app_guid: &str) -> Result<Vec<Route>> {
        self.get_all_pages(&format!("/v2/apps/{}/routes", app_guid))
            .await
    }
}
