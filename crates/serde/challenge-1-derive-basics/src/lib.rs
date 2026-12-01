/// A user, as the public API sends it.
#[derive(Debug, Clone, PartialEq)]
pub struct User {
    pub id: u64,
    pub user_name: String,
    pub display_name: Option<String>,
    pub email_verified: bool,
    pub roles: Vec<Role>,
    pub kind: AccountKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Admin,
    Editor,
    Viewer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountKind {
    Personal,
    Business,
}

/// An editor's settings file.
#[derive(Debug, Clone, PartialEq)]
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
    todo!("parse a user from {} bytes of JSON", json.len())
}

/// The compact JSON the API sends for `user`.
pub fn user_to_json(user: &User) -> String {
    todo!("write user {} as JSON", user.id)
}

/// Parses a settings file. Missing keys take their default value, and
/// unknown keys are an error.
pub fn parse_settings(json: &str) -> Result<Settings, serde_json::Error> {
    todo!("parse settings from {} bytes of JSON", json.len())
}

/// `settings` as a settings file: pretty-printed JSON.
pub fn settings_to_json(settings: &Settings) -> String {
    todo!("write the settings with the {:?} theme", settings.theme)
}

/// The value at `pointer`, a JSON Pointer such as `/owner/address/city`, in
/// any JSON document: the text itself for a string, compact JSON for anything
/// else. `None` if `json` isn't valid JSON or nothing is at `pointer`.
pub fn read_field(json: &str, pointer: &str) -> Option<String> {
    todo!("read {pointer} from {} bytes of JSON", json.len())
}
