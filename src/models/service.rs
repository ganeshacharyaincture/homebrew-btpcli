use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceInstance {
    pub guid: String,
    pub name: String,
    pub service_plan_guid: Option<String>,
    pub service_plan_name: Option<String>,
    pub service_name: Option<String>,
    pub service_label: Option<String>,
    pub space_guid: String,
    pub space_name: Option<String>,
    pub org_name: Option<String>,
    pub last_operation: Option<ServiceLastOperation>,
    pub tags: Option<Vec<String>>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceLastOperation {
    #[serde(rename = "type")]
    pub operation_type: String,
    pub state: String,
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServicePlan {
    pub guid: String,
    pub name: String,
    pub description: Option<String>,
    pub service_guid: String,
    pub service_name: Option<String>,
    pub free: Option<bool>,
    pub visible: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceBinding {
    pub guid: String,
    pub service_instance_guid: String,
    pub app_guid: String,
    pub app_name: Option<String>,
    pub service_instance_name: Option<String>,
    pub credentials: Option<serde_json::Value>,
    pub created_at: String,
    pub updated_at: String,
}
