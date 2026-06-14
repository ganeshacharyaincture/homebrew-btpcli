use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Org {
    pub guid: String,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
    pub metadata: crate::models::app::Metadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Space {
    pub guid: String,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
    pub metadata: crate::models::app::Metadata,
    pub relationships: Option<SpaceRelationships>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpaceRelationships {
    pub organization: crate::models::app::Relationship,
}
