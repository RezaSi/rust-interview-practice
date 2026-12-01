[View the Scoreboard](SCOREBOARD.md)

# Serde Challenge 1: Derive Basics

Most Rust code that reads or writes JSON never touches a parser. It describes its data as structs and enums, derives `Serialize` and `Deserialize`, and lets serde_json do the rest. The work is in the details: matching the API's field names, deciding what a missing field means, and getting a useful error when the JSON is wrong. In this challenge you'll map a user record from an API and an editor's settings file, and read single values out of JSON of any shape.

## Challenge Requirements

The types are in the starter code. Add the derives and serde attributes they need, and implement the five functions.

- **Users** come from a public API.
  - Field names are camelCase (`userName`, `displayName`, `emailVerified`), and `kind` is called `type` in JSON.
  - Roles and account types are lowercase strings: `"admin"`, `"editor"`, `"viewer"`, `"personal"` and `"business"`. Anything else is an error.
  - `id`, `userName` and `type` are required. A missing `displayName` is `None`, a missing `emailVerified` is `false`, and missing `roles` are an empty list.
  - Fields the struct doesn't know are ignored, so the client keeps working when the API adds new ones.
  - `user_to_json` writes compact JSON with the same names, and leaves `displayName` out entirely when it's `None`, rather than writing `null`.
- **Settings** come from a file people edit by hand.
  - The keys are camelCase too: `theme`, `fontSize`, `autoSave`, `recentFiles`.
  - A missing key takes its value from `Settings::default()`, so `{}` is a valid file.
  - An unknown key is an error, so that a typo like `fontsize` isn't silently ignored.
  - `settings_to_json` writes pretty-printed JSON with two-space indentation, with the keys in the order the struct declares them.
- **`read_field`** reads one value out of any JSON document, found with a JSON Pointer such as `/owner/address/city` (RFC 6901). A string comes back as its text, anything else as compact JSON. It's `None` when the document isn't valid JSON or nothing is at that path.

The errors are serde_json's own, which say what went wrong and where, as a line and column.

## Types and Function Signatures

```rust
pub struct User {
    pub id: u64,
    pub user_name: String,
    pub display_name: Option<String>,
    pub email_verified: bool,
    pub roles: Vec<Role>,
    pub kind: AccountKind,
}

pub enum Role { Admin, Editor, Viewer }

pub enum AccountKind { Personal, Business }

pub struct Settings {
    pub theme: String,
    pub font_size: u8,
    pub auto_save: bool,
    pub recent_files: Vec<String>,
}

pub fn parse_user(json: &str) -> Result<User, serde_json::Error>;
pub fn user_to_json(user: &User) -> String;
pub fn parse_settings(json: &str) -> Result<Settings, serde_json::Error>;
pub fn settings_to_json(settings: &Settings) -> String;
pub fn read_field(json: &str, pointer: &str) -> Option<String>;
```

`Settings` implements `Default` in the starter code: the light theme, a font size of 14, auto-save on and no recent files.

## Examples

A user, as the API sends it:

```json
{
  "id": 7,
  "userName": "ada",
  "displayName": "Ada Lovelace",
  "emailVerified": true,
  "roles": ["admin", "editor"],
  "type": "business"
}
```

A settings file that only changes two things:

```json
{
  "theme": "dark",
  "fontSize": 16
}
```

parses to `Settings { theme: "dark", font_size: 16, auto_save: true, recent_files: [] }`.

Reading single values:

```rust
let json = r#"{"owner": {"address": {"city": "London"}}, "tags": ["math", 1843]}"#;

read_field(json, "/owner/address/city"); // Some("London")
read_field(json, "/tags/1");             // Some("1843")
read_field(json, "/tags");               // Some(r#"["math",1843]"#)
read_field(json, "/owner/name");         // None
```

## Testing Requirements

Your solution must pass tests for:

- reading a user with every field, and with only the required ones
- ignoring fields the API added that the struct doesn't know
- rejecting a user without `id`, `userName` or `type`, or with an unknown role or account type, with serde_json's error messages
- errors that point at the line and column of the problem
- writing a user with the API's field names, as compact JSON, without `displayName` when there is none
- users surviving a round trip through JSON
- settings files with missing keys, unknown keys and out-of-range values
- writing a settings file in exactly the pretty-printed format above
- following JSON Pointers into objects and arrays, including the escapes `~0` and `~1`, and returning `None` when there's nothing to read

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh crates/serde/challenge-1-derive-basics` from the repository root. It copies the starter code to `crates/serde/challenge-1-derive-basics/submissions/<your-username>/solution.rs`.
- **Add** the derives and attributes, and implement the five functions.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd crates/serde/challenge-1-derive-basics/submissions/<your-username>
cargo test
```

Or from the challenge's directory:

```bash
./run_tests.sh <your-username>
```

The first build compiles serde and serde_json, which takes a little while. Later runs only recompile your code.
