use anyhow::Result;

use crate::api::client::ApiClient;
use crate::auth::store::TokenStore;
use crate::models::app::*;
use crate::utils::format;

pub async fn whoami() -> Result<()> {
    let store = TokenStore::load()?;
    let mut client = ApiClient::new(store.clone());

    eprintln!("API Endpoint: {}", store.api_endpoint);
    if let Some(user) = &store.user_name {
        eprintln!("User:        {}", user);
    }
    if let Some(org) = &store.org_name {
        eprintln!("Org:         {}", org);
    }
    if let Some(space) = &store.space_name {
        eprintln!("Space:       {}", space);
    }

    // fetch orgs if not cached
    if store.org_guid.is_none() || store.org_name.is_none() {
        let orgs = client.list_orgs().await?;
        if !orgs.is_empty() {
            eprintln!("Available orgs:");
            for o in &orgs {
                eprintln!("  {} ({})", o.name, o.guid);
            }
        }
    }

    Ok(())
}

pub async fn target(org: Option<String>, space: Option<String>) -> Result<()> {
    let mut store = TokenStore::load()?;
    let mut client = ApiClient::new(store.clone());

    if let Some(org_name) = &org {
        let orgs = client.list_orgs().await?;
        let found = orgs
            .iter()
            .find(|o| o.name == *org_name || o.guid == *org_name)
            .ok_or_else(|| {
                anyhow::anyhow!("Org '{}' not found", org_name)
            })?;
        store.org_guid = Some(found.guid.clone());
        store.org_name = Some(found.name.clone());
        eprintln!("Targeted org: {}", found.name);
    }

    if let Some(space_name) = &space {
        let org_guid = store
            .org_guid
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("No org targeted — use --org first"))?;
        let spaces = client.list_spaces(org_guid).await?;
        let found = spaces
            .iter()
            .find(|s| s.name == *space_name || s.guid == *space_name)
            .ok_or_else(|| {
                anyhow::anyhow!("Space '{}' not found in current org", space_name)
            })?;
        store.space_guid = Some(found.guid.clone());
        store.space_name = Some(found.name.clone());
        eprintln!("Targeted space: {}", found.name);
    }

    store.save()?;
    Ok(())
}

pub async fn app_details(name: &str, json: bool) -> Result<()> {
    let store = TokenStore::load()?;
    let mut client = ApiClient::new(store);

    let apps = client.list_apps().await?;
    let app = apps
        .iter()
        .find(|a| a.name == name || a.guid == name)
        .ok_or_else(|| anyhow::anyhow!("App '{}' not found", name))?;

    let detail = client.get_app(&app.guid).await?;
    let processes = client.get_app_processes(&app.guid).await?;
    let routes = client.list_app_routes(&app.guid).await?;
    let env = client.get_app_env(&app.guid).await?;

    if json {
        let output = serde_json::json!({
            "app": detail,
            "processes": processes,
            "routes": routes,
            "env": env,
        });
        println!("{}", serde_json::to_string_pretty(&output)?);
    } else {
        eprintln!("Name:      {}", detail.name);
        eprintln!("GUID:      {}", detail.guid);
        eprintln!("State:     {}", detail.state.as_str());
        eprintln!(
            "Buildpack: {}",
            detail
                .lifecycle
                .data
                .buildpacks
                .first()
                .unwrap_or(&String::from("unknown"))
        );
        eprintln!("Stack:     {}", detail.lifecycle.data.stack);
        eprintln!("Created:   {}", detail.created_at);
        eprintln!("Updated:   {}", detail.updated_at);
        eprintln!();
        eprintln!("Routes:");
        for r in &routes {
            eprintln!("  {}", r.url);
        }
        eprintln!();
        eprintln!("Processes:");
        eprintln!(
            "  {:<12} {:<10} {:<10} {:<10}",
            "Type", "Instances", "Memory", "Disk"
        );
        for p in &processes {
            eprintln!(
                "  {:<12} {:<10} {:<10} {:<10}",
                p.process_type,
                p.instances,
                format::format_bytes(p.memory_in_mb),
                format::format_bytes(p.disk_in_mb)
            );
        }
        if let Some(vars) = env.environment_variables {
            if let Some(obj) = vars.as_object() {
                if !obj.is_empty() {
                    eprintln!();
                    eprintln!("Environment variables:");
                    for (k, v) in obj {
                        eprintln!("  {}={}", k, v);
                    }
                }
            }
        }
    }

    Ok(())
}

pub async fn list_services() -> Result<()> {
    let store = TokenStore::load()?;
    let mut client = ApiClient::new(store);

    let services = client.list_service_instances().await?;
    if services.is_empty() {
        eprintln!("No service instances found.");
        return Ok(());
    }

    eprintln!("{:<30} {:<20} {:<20} {:<15}", "Name", "Service", "Plan", "State");
    eprintln!("{}", "-".repeat(85));
    for s in &services {
        let state = s
            .last_operation
            .as_ref()
            .map(|o| o.state.as_str())
            .unwrap_or("unknown");
        eprintln!(
            "{:<30} {:<20} {:<20} {:<15}",
            s.name,
            s.service_label.clone().unwrap_or_default(),
            s.service_plan_name.clone().unwrap_or_default(),
            state
        );
    }

    Ok(())
}

pub async fn push(
    path: &str,
    name: Option<&str>,
    memory: Option<i32>,
    disk: Option<i32>,
    instances: Option<i32>,
    _buildpacks: Option<&str>,
) -> Result<()> {
    let store = TokenStore::load()?;
    let mut client = ApiClient::new(store.clone());

    let app_name = name
        .or_else(|| {
            std::path::Path::new(path)
                .file_stem()
                .and_then(|s| s.to_str())
        })
        .ok_or_else(|| {
            anyhow::anyhow!("Could not determine app name — use --name")
        })?;

    let space_guid = store.space_guid.as_ref().ok_or_else(|| {
        anyhow::anyhow!("No space targeted — run `btpcli target -s <space>` first")
    })?;

    eprintln!("Pushing app '{}' from {}...", app_name, path);

    // check if app exists
    let existing_apps = client.list_apps().await?;
    let existing = existing_apps.iter().find(|a| a.name == app_name);

    let app = if let Some(e) = existing {
        eprintln!("Updating existing app {}", e.guid);
        client.get_app(&e.guid).await?;
        client.update_app(&e.guid, &UpdateAppRequest {
            name: None,
            lifecycle: None,
            metadata: None,
        }).await?;
        App {
            guid: e.guid.clone(),
            name: e.name.clone(),
            state: e.state.clone(),
            lifecycle: e.lifecycle.clone(),
            metadata: e.metadata.clone(),
            relationships: e.relationships.clone(),
            created_at: e.created_at.clone(),
            updated_at: e.updated_at.clone(),
        }
    } else {
        let create_req = CreateAppRequest {
            name: app_name.to_string(),
            relationships: CreateAppRelationships {
                space: RelationshipData {
                    guid: space_guid.clone(),
                },
            },
            lifecycle: None,
        };
        eprintln!("Creating app...");
        client.create_app(&create_req).await?
    };

    eprintln!("App GUID: {}", app.guid);

    // create package
    eprintln!("Creating package...");
    let package = client
        .create_package(&app.guid, "bits")
        .await?;
    eprintln!("Package GUID: {}", package.guid);

    // for a real push we'd zip the directory, but for now we upload the path directly
    eprintln!("Uploading package...");
    let uploaded = client
        .upload_package(&package.guid, path)
        .await?;
    eprintln!("Package uploaded: {}", uploaded.state);

    // create build
    eprintln!("Creating build...");
    let build = client.create_build(&package.guid).await?;
    eprintln!("Build GUID: {} [{}]", build.guid, build.state);

    // poll build
    loop {
        let builds = client.list_builds(&app.guid).await?;
        let current = builds.iter().find(|b| b.guid == build.guid);

        if let Some(b) = current {
            match b.state.as_str() {
                "STAGED" => {
                    if let Some(ref droplet) = b.droplet {
                        eprintln!("Assigning droplet {}...", droplet.guid);
                        client.assign_droplet(&app.guid, &droplet.guid).await?;
                    }
                    break;
                }
                "FAILED" => {
                    let err = b.error.clone().unwrap_or_default();
                    anyhow::bail!("Build failed: {}", err);
                }
                _ => {
                    eprintln!("  Build state: {}", b.state);
                    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
                }
            }
        } else {
            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
        }
    }

    // scale if needed
    if memory.is_some() || disk.is_some() || instances.is_some() {
        let processes = client.get_app_processes(&app.guid).await?;
        if let Some(web_process) = processes.iter().find(|p| p.process_type == "web") {
            let scale_req = ScaleProcessRequest {
                instances,
                memory_in_mb: memory,
                disk_in_mb: disk,
            };
            client
                .scale_process(&web_process.guid, &scale_req)
                .await?;
            eprintln!("Scaled process.");
        }
    }

    // start
    eprintln!("Starting app...");
    match client.start_app(&app.guid).await {
        Ok(a) => {
            eprintln!("App '{}' started. State: {}", a.name, a.state.as_str());
        }
        Err(e) => {
            eprintln!("Warning: start returned: {}", e);
        }
    }

    Ok(())
}

pub async fn scale(
    name: &str,
    instances: Option<i32>,
    memory: Option<i32>,
    disk: Option<i32>,
) -> Result<()> {
    let store = TokenStore::load()?;
    let mut client = ApiClient::new(store);

    let apps = client.list_apps().await?;
    let app = apps
        .iter()
        .find(|a| a.name == name || a.guid == name)
        .ok_or_else(|| anyhow::anyhow!("App '{}' not found", name))?;

    let processes = client.get_app_processes(&app.guid).await?;
    let web_process = processes
        .iter()
        .find(|p| p.process_type == "web")
        .ok_or_else(|| anyhow::anyhow!("No 'web' process found for app '{}'", name))?;

    let req = ScaleProcessRequest {
        instances,
        memory_in_mb: memory,
        disk_in_mb: disk,
    };

    let scaled = client.scale_process(&web_process.guid, &req).await?;
    eprintln!(
        "Scaled '{}': instances={}, memory={}, disk={}",
        name,
        scaled.instances,
        format::format_bytes(scaled.memory_in_mb),
        format::format_bytes(scaled.disk_in_mb)
    );

    Ok(())
}

pub async fn start(name: &str) -> Result<()> {
    let store = TokenStore::load()?;
    let mut client = ApiClient::new(store);

    let apps = client.list_apps().await?;
    let app = apps
        .iter()
        .find(|a| a.name == name || a.guid == name)
        .ok_or_else(|| anyhow::anyhow!("App '{}' not found", name))?;

    client.start_app(&app.guid).await?;
    eprintln!("Started '{}'.", app.name);
    Ok(())
}

pub async fn stop(name: &str) -> Result<()> {
    let store = TokenStore::load()?;
    let mut client = ApiClient::new(store);

    let apps = client.list_apps().await?;
    let app = apps
        .iter()
        .find(|a| a.name == name || a.guid == name)
        .ok_or_else(|| anyhow::anyhow!("App '{}' not found", name))?;

    client.stop_app(&app.guid).await?;
    eprintln!("Stopped '{}'.", app.name);
    Ok(())
}

pub async fn restart(name: &str) -> Result<()> {
    let store = TokenStore::load()?;
    let mut client = ApiClient::new(store);

    let apps = client.list_apps().await?;
    let app = apps
        .iter()
        .find(|a| a.name == name || a.guid == name)
        .ok_or_else(|| anyhow::anyhow!("App '{}' not found", name))?;

    client.restart_app(&app.guid).await?;
    eprintln!("Restarted '{}'.", app.name);
    Ok(())
}

pub async fn restage(name: &str) -> Result<()> {
    let store = TokenStore::load()?;
    let mut client = ApiClient::new(store);

    let apps = client.list_apps().await?;
    let app = apps
        .iter()
        .find(|a| a.name == name || a.guid == name)
        .ok_or_else(|| anyhow::anyhow!("App '{}' not found", name))?;

    client.restage_app(&app.guid).await?;
    eprintln!("Restaged '{}'.", app.name);
    Ok(())
}

pub async fn delete(name: &str, force: bool) -> Result<()> {
    let store = TokenStore::load()?;
    let mut client = ApiClient::new(store);

    let apps = client.list_apps().await?;
    let app = apps
        .iter()
        .find(|a| a.name == name || a.guid == name)
        .ok_or_else(|| anyhow::anyhow!("App '{}' not found", name))?;

    if !force {
        eprintln!("Are you sure you want to delete '{}'? [y/N]", app.name);
        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;
        if input.trim().to_lowercase() != "y" {
            eprintln!("Cancelled.");
            return Ok(());
        }
    }

    client.delete_app(&app.guid).await?;
    eprintln!("Deleted '{}'.", app.name);
    Ok(())
}

pub async fn logs(name: &str, recent: bool, _tail: bool) -> Result<()> {
    let store = TokenStore::load()?;
    let mut client = ApiClient::new(store);

    let apps = client.list_apps().await?;
    let app = apps
        .iter()
        .find(|a| a.name == name || a.guid == name)
        .ok_or_else(|| anyhow::anyhow!("App '{}' not found", name))?;

    // CF logs endpoint via doppler
    let path = if recent {
        format!("/apps/{}/recent_logs", app.guid)
    } else {
        format!("/apps/{}/logs", app.guid)
    };

    // use v2-style log endpoint
    let stream = client
        .http
        .get(format!("{}{}", client.api_endpoint, path))
        .bearer_auth(&client.token_store.access_token)
        .send()
        .await?;

    let full_body = stream.text().await?;
    for line in full_body.lines() {
        if !line.trim().is_empty() {
            println!("{}", line.trim());
        }
    }

    Ok(())
}

pub async fn env(name: &str) -> Result<()> {
    let store = TokenStore::load()?;
    let mut client = ApiClient::new(store);

    let apps = client.list_apps().await?;
    let app = apps
        .iter()
        .find(|a| a.name == name || a.guid == name)
        .ok_or_else(|| anyhow::anyhow!("App '{}' not found", name))?;

    let env = client.get_app_env(&app.guid).await?;
    if let Some(vars) = env.environment_variables {
        if let Some(obj) = vars.as_object() {
            for (k, v) in obj {
                println!("{}={}", k, v);
            }
        }
    }

    Ok(())
}

pub async fn set_env(name: &str, key: &str, value: &str) -> Result<()> {
    let store = TokenStore::load()?;
    let mut client = ApiClient::new(store);

    let apps = client.list_apps().await?;
    let app = apps
        .iter()
        .find(|a| a.name == name || a.guid == name)
        .ok_or_else(|| anyhow::anyhow!("App '{}' not found", name))?;

    let mut vars = std::collections::HashMap::new();
    vars.insert(key.to_string(), serde_json::Value::String(value.to_string()));
    client.set_env_var(&app.guid, &vars).await?;
    eprintln!("Set {}={} for '{}'.", key, value, app.name);
    Ok(())
}

pub async fn unset_env(name: &str, key: &str) -> Result<()> {
    let store = TokenStore::load()?;
    let mut client = ApiClient::new(store);

    let apps = client.list_apps().await?;
    let app = apps
        .iter()
        .find(|a| a.name == name || a.guid == name)
        .ok_or_else(|| anyhow::anyhow!("App '{}' not found", name))?;

    client.unset_env_var(&app.guid, key).await?;
    eprintln!("Unset {} for '{}'.", key, app.name);
    Ok(())
}
