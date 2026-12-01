use std::time::Duration;

use axum::Router;
use serde::{Deserialize, Serialize};

/// Everything the API needs to know at startup.
#[derive(Debug, Clone)]
pub struct AuthConfig {
    /// The secret that signs and verifies tokens (HS256).
    pub jwt_secret: String,
    /// The bcrypt cost: 12 in production, 4 in tests, where speed matters.
    pub bcrypt_cost: u32,
    /// How long a token stays valid after it's issued.
    pub token_lifetime: Duration,
    /// The password of the built-in `admin` account, user 1.
    pub admin_password: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct User {
    pub id: u64,
    pub username: String,
    pub email: String,
    pub role: Role,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    User,
    Admin,
}

/// The claims inside every token: the user's id as a string, their role when
/// the token was issued, and when it was issued and expires, in seconds since
/// the Unix epoch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub role: Role,
    pub iat: u64,
    pub exp: u64,
}

/// The shape of every response body.
#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Hashes a password with bcrypt at the given cost.
pub fn hash_password(password: &str, cost: u32) -> String {
    todo!("hash a {}-byte password at cost {cost}", password.len())
}

/// Whether `password` matches a hash made by `hash_password`.
pub fn verify_password(password: &str, hash: &str) -> bool {
    todo!(
        "check a {}-byte password against a {}-byte hash",
        password.len(),
        hash.len()
    )
}

/// The API's router, with a store of its own that holds only the `admin`
/// account.
pub fn app(config: AuthConfig) -> Router {
    todo!(
        "build the router for {} second tokens",
        config.token_lifetime.as_secs()
    )
}
