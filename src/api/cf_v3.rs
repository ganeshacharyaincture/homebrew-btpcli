use anyhow::{Context, Result};

use crate::api::client::ApiClient;
use crate::models::app::*;
use crate::models::org::{Org, Space};

impl ApiClient {
    pub async fn list_apps(&mut self) -> Result<Vec<App>> {
        self.get_all_pages("/v3/apps").await
    }

    pub async fn get_app(&mut self, guid: &str) -> Result<AppDetail> {
        self.get(&format!("/v3/apps/{}", guid)).await
    }

    pub async fn get_app_env(&mut self, guid: &str) -> Result<AppEnv> {
        self.get(&format!("/v3/apps/{}/env", guid)).await
    }

    pub async fn get_app_processes(&mut self, guid: &str) -> Result<Vec<Process>> {
        self.get_all_pages(&format!("/v3/apps/{}/processes", guid))
            .await
    }

    pub async fn get_process(&mut self, guid: &str) -> Result<Process> {
        self.get(&format!("/v3/processes/{}", guid)).await
    }

    pub async fn scale_process(
        &mut self,
        process_guid: &str,
        request: &ScaleProcessRequest,
    ) -> Result<Process> {
        self.post_no_response(
            &format!("/v3/processes/{}/actions/scale", process_guid),
            request,
        )
        .await?;
        // CF v3 scale is async; refetch the process to get updated state
        self.get_process(process_guid).await
    }

    pub async fn start_app(&mut self, guid: &str) -> Result<App> {
        self.post(
            &format!("/v3/apps/{}/actions/start", guid),
            &serde_json::json!({}),
        )
        .await
    }

    pub async fn stop_app(&mut self, guid: &str) -> Result<App> {
        self.post(
            &format!("/v3/apps/{}/actions/stop", guid),
            &serde_json::json!({}),
        )
        .await
    }

    pub async fn restart_app(&mut self, guid: &str) -> Result<App> {
        self.post_no_response(
            &format!("/v3/apps/{}/actions/restart", guid),
            &serde_json::json!({}),
        )
        .await?;
        self.get_app(guid).await.map(|a| App {
            guid: a.guid,
            name: a.name,
            state: a.state,
            lifecycle: a.lifecycle,
            metadata: a.metadata,
            relationships: a.relationships,
            created_at: a.created_at,
            updated_at: a.updated_at,
        })
    }

    pub async fn restage_app(&mut self, guid: &str) -> Result<App> {
        self.post_no_response(
            &format!("/v3/apps/{}/actions/restage", guid),
            &serde_json::json!({}),
        )
        .await?;
        self.get_app(guid).await.map(|a| App {
            guid: a.guid,
            name: a.name,
            state: a.state,
            lifecycle: a.lifecycle,
            metadata: a.metadata,
            relationships: a.relationships,
            created_at: a.created_at,
            updated_at: a.updated_at,
        })
    }

    pub async fn delete_app(&mut self, guid: &str) -> Result<()> {
        self.delete(&format!("/v3/apps/{}", guid)).await
    }

    pub async fn create_app(
        &mut self,
        request: &CreateAppRequest,
    ) -> Result<App> {
        self.post("/v3/apps", request).await
    }

    pub async fn update_app(
        &mut self,
        guid: &str,
        request: &UpdateAppRequest,
    ) -> Result<App> {
        self.patch(&format!("/v3/apps/{}", guid), request).await
    }

    pub async fn set_env_var(
        &mut self,
        guid: &str,
        vars: &std::collections::HashMap<String, serde_json::Value>,
    ) -> Result<AppEnv> {
        let req = serde_json::json!({ "var": vars });
        self.patch(&format!("/v3/apps/{}/environment_variables", guid), &req)
            .await
    }

    pub async fn unset_env_var(
        &mut self,
        guid: &str,
        var_name: &str,
    ) -> Result<()> {
        let req = serde_json::json!({ var_name: null });
        self.patch::<serde_json::Value, _>(
            &format!("/v3/apps/{}/environment_variables", guid),
            &req,
        )
        .await?;
        Ok(())
    }

    pub async fn list_orgs(&mut self) -> Result<Vec<Org>> {
        self.get_all_pages("/v3/organizations").await
    }

    pub async fn list_spaces(&mut self, org_guid: &str) -> Result<Vec<Space>> {
        self.get_all_pages(&format!("/v3/spaces?organization_guids={}", org_guid))
            .await
    }

    pub async fn list_stacks(&mut self) -> Result<Vec<Stack>> {
        self.get_all_pages("/v3/stacks").await
    }

    pub async fn list_packages(&mut self, app_guid: &str) -> Result<Vec<Package>> {
        self.get_all_pages(&format!("/v3/apps/{}/packages", app_guid))
            .await
    }

    pub async fn create_package(
        &mut self,
        app_guid: &str,
        package_type: &str,
    ) -> Result<Package> {
        self.post(
            &format!("/v3/apps/{}/packages", app_guid),
            &serde_json::json!({ "type": package_type }),
        )
        .await
    }

    pub async fn upload_package(
        &mut self,
        package_guid: &str,
        bits_path: &str,
    ) -> Result<Package> {
        let url = format!(
            "{}/v3/packages/{}/upload",
            self.api_endpoint, package_guid
        );

        let file_bytes = std::fs::read(bits_path)
            .context("could not read package bits file")?;

        self.ensure_token().await?;
        let resp = self
            .http
            .post(&url)
            .headers(self.auth_headers()?)
            .body(file_bytes)
            .send()
            .await
            .context(format!("upload to {} failed", url))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            anyhow::bail!("package upload failed ({}): {}", status, body);
        }

        resp.json().await.context("could not parse package response")
    }

    pub async fn create_build(
        &mut self,
        package_guid: &str,
    ) -> Result<Build> {
        self.post(
            "/v3/builds",
            &serde_json::json!({ "package": { "guid": package_guid } }),
        )
        .await
    }

    pub async fn list_builds(
        &mut self,
        app_guid: &str,
    ) -> Result<Vec<Build>> {
        self.get_all_pages(&format!("/v3/apps/{}/builds", app_guid))
            .await
    }

    pub async fn get_droplet(&mut self, guid: &str) -> Result<Droplet> {
        self.get(&format!("/v3/droplets/{}", guid)).await
    }

    pub async fn list_droplets(
        &mut self,
        app_guid: &str,
    ) -> Result<Vec<Droplet>> {
        self.get_all_pages(&format!("/v3/apps/{}/droplets", app_guid))
            .await
    }

    pub async fn assign_droplet(
        &mut self,
        app_guid: &str,
        droplet_guid: &str,
    ) -> Result<()> {
        self.patch::<serde_json::Value, _>(
            &format!("/v3/apps/{}/relationships/current_droplet", app_guid),
            &serde_json::json!({ "data": { "guid": droplet_guid } }),
        )
        .await?;
        Ok(())
    }

    pub async fn list_deployments(
        &mut self,
        app_guid: &str,
    ) -> Result<Vec<Deployment>> {
        self.get_all_pages(&format!("/v3/apps/{}/deployments", app_guid))
            .await
    }
}
