use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct App {
    pub guid: String,
    pub name: String,
    pub state: AppState,
    pub lifecycle: Lifecycle,
    pub metadata: Metadata,
    pub relationships: Option<AppRelationships>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppState {
    STARTED,
    STOPPED,
    CRASHED,
    #[serde(untagged)]
    Unknown(String),
}

impl AppState {
    pub fn as_str(&self) -> &str {
        match self {
            AppState::STARTED => "STARTED",
            AppState::STOPPED => "STOPPED",
            AppState::CRASHED => "CRASHED",
            AppState::Unknown(s) => s.as_str(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lifecycle {
    #[serde(rename = "type")]
    pub lifecycle_type: String,
    pub data: LifecycleData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifecycleData {
    #[serde(default)]
    pub buildpacks: Vec<String>,
    #[serde(default)]
    pub stack: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Metadata {
    pub labels: Option<serde_json::Value>,
    pub annotations: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppRelationships {
    pub space: Relationship,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Relationship {
    pub data: RelationshipData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelationshipData {
    pub guid: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppDetail {
    pub guid: String,
    pub name: String,
    pub state: AppState,
    pub lifecycle: Lifecycle,
    pub metadata: Metadata,
    pub created_at: String,
    pub updated_at: String,
    pub relationships: Option<AppRelationships>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Process {
    pub guid: String,
    #[serde(rename = "type")]
    pub process_type: String,
    pub instances: i32,
    pub memory_in_mb: i32,
    pub disk_in_mb: i32,
    pub command: Option<String>,
    pub health_check: Option<HealthCheck>,
    pub relationships: Option<ProcessRelationships>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheck {
    #[serde(rename = "type")]
    pub health_check_type: String,
    pub data: Option<HealthCheckData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckData {
    pub endpoint: Option<String>,
    pub timeout: Option<i32>,
    pub invocation_timeout: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessRelationships {
    pub app: Relationship,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Package {
    pub guid: String,
    #[serde(rename = "type")]
    pub package_type: String,
    pub state: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Build {
    pub guid: String,
    pub state: String,
    pub created_at: String,
    pub updated_at: String,
    pub error: Option<String>,
    pub droplet: Option<DropletRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DropletRef {
    pub guid: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Droplet {
    pub guid: String,
    pub state: String,
    pub lifecycle: Lifecycle,
    pub stack: Option<String>,
    pub buildpacks: Option<Vec<BuildpackInfo>>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildpackInfo {
    pub name: String,
    pub detect_output: Option<String>,
    pub version: Option<String>,
    pub buildpack_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deployment {
    pub guid: String,
    pub state: String,
    pub status: Option<DeploymentStatus>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentStatus {
    pub value: String,
    pub reason: Option<String>,
    pub details: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Route {
    pub guid: String,
    pub host: Option<String>,
    pub path: Option<String>,
    pub url: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppEnv {
    pub environment_variables: Option<serde_json::Value>,
    pub staging_env_json: Option<serde_json::Value>,
    pub running_env_json: Option<serde_json::Value>,
    pub system_env_json: Option<serde_json::Value>,
    pub application_env_json: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stack {
    pub guid: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    pub pagination: Pagination,
    pub resources: Vec<T>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pagination {
    pub total_results: i64,
    pub total_pages: i64,
    pub first: Option<PaginationHref>,
    pub last: Option<PaginationHref>,
    pub next: Option<PaginationHref>,
    pub previous: Option<PaginationHref>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationHref {
    pub href: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAppRequest {
    pub name: String,
    pub relationships: CreateAppRelationships,
    pub lifecycle: Option<Lifecycle>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAppRelationships {
    pub space: RelationshipData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateAppRequest {
    pub name: Option<String>,
    pub lifecycle: Option<Lifecycle>,
    pub metadata: Option<Metadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScaleProcessRequest {
    pub instances: Option<i32>,
    pub memory_in_mb: Option<i32>,
    pub disk_in_mb: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvVarRequest {
    #[serde(flatten)]
    pub vars: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub message: String,
    pub timestamp: String,
    pub source_type: Option<String>,
    pub source_instance: Option<String>,
}
