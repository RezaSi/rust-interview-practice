use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A user, as the public API sends it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: u64,
    pub user_name: String,
    // A missing Option is None without being told; skip_serializing_if
    // leaves it out of the output instead of writing null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(default)]
    pub email_verified: bool,
    #[serde(default)]
    pub roles: Vec<Role>,
    // `type` is a keyword in Rust, so the field has another name.
    #[serde(rename = "type")]
    pub kind: AccountKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Admin,
    Editor,
    Viewer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccountKind {
    Personal,
    Business,
}

/// An editor's settings file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// `default` on the container fills every missing field from Settings::default().
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct Settings {
    pub theme: String,
    pub font_size: u8,
    pub auto_save: bool,
    pub recent_files: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: String::from("light"),
            font_size: 14,
            auto_save: true,
            recent_files: Vec::new(),
        }
    }
}

/// Parses one user from the API's JSON.
pub fn parse_user(json: &str) -> Result<User, serde_json::Error> {
    serde_json::from_str(json)
}

/// The compact JSON the API sends for `user`.
pub fn user_to_json(user: &User) -> String {
    // Only maps with non-string keys or failing Serialize impls can fail.
    serde_json::to_string(user).expect("a User always serializes")
}

/// Parses a settings file. Missing keys take their default value, and
/// unknown keys are an error.
pub fn parse_settings(json: &str) -> Result<Settings, serde_json::Error> {
    serde_json::from_str(json)
}

/// `settings` as a settings file: pretty-printed JSON.
pub fn settings_to_json(settings: &Settings) -> String {
    serde_json::to_string_pretty(settings).expect("Settings always serialize")
}

/// The value at `pointer`, a JSON Pointer such as `/owner/address/city`, in
/// any JSON document: the text itself for a string, compact JSON for anything
/// else. `None` if `json` isn't valid JSON or nothing is at `pointer`.
pub fn read_field(json: &str, pointer: &str) -> Option<String> {
    let document: Value = serde_json::from_str(json).ok()?;
    match document.pointer(pointer)? {
        Value::String(text) => Some(text.clone()),
        other => Some(other.to_string()),
    }
}
