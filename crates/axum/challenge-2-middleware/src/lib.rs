use axum::Router;
use serde::{Deserialize, Serialize};

/// The key that may do everything.
pub const ADMIN_KEY: &str = "admin-key-123";
/// The key that may create and update articles, but not delete them or see
/// the stats.
pub const USER_KEY: &str = "user-key-456";
/// How many requests each client may make per minute.
pub const RATE_LIMIT: u32 = 100;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Article {
    pub id: u64,
    pub title: String,
    pub content: String,
    pub author: String,
}

/// The shape of every JSON response body.
#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// The API's router, with its middleware and a fresh store holding the two
/// sample articles.
pub fn app() -> Router {
    todo!("build the router and its middleware")
}
