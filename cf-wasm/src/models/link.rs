use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct Link {
    pub id: String,
    pub user_id: String,
    pub title: Option<String>,
    pub url: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateLinkRequest {
    pub title: Option<String>,
    pub url: String,
}

#[derive(Debug, Serialize)]
pub struct LinkResponse {
    pub id: String,
    pub user_id: String,
    pub title: Option<String>,
    pub url: String,
    pub created_at: String,
    pub username: Option<String>,
}