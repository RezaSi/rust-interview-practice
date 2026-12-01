use serde_challenge_1::{
    AccountKind, Role, Settings, User, parse_settings, parse_user, read_field, settings_to_json,
    user_to_json,
};
use serde_json::{Value, json};

fn ada() -> User {
    User {
        id: 7,
        user_name: String::from("ada"),
        display_name: Some(String::from("Ada Lovelace")),
        email_verified: true,
        roles: vec![Role::Admin, Role::Editor],
        kind: AccountKind::Business,
    }
}

fn as_value(json: &str) -> Value {
    serde_json::from_str(json).unwrap_or_else(|error| panic!("invalid JSON ({error}): {json}"))
}

// ---------------------------------------------------------------------------
// Users
// ---------------------------------------------------------------------------

#[test]
fn parse_user_reads_every_field() {
    let json = r#"{
        "id": 7,
        "userName": "ada",
        "displayName": "Ada Lovelace",
        "emailVerified": true,
        "roles": ["admin", "editor"],
        "type": "business"
    }"#;
    assert_eq!(parse_user(json).expect("a valid user"), ada());
}

#[test]
fn parse_user_fills_in_optional_fields() {
    let user =
        parse_user(r#"{"id": 8, "userName": "grace", "type": "personal"}"#).expect("a valid user");
    assert_eq!(
        user,
        User {
            id: 8,
            user_name: String::from("grace"),
            display_name: None,
            email_verified: false,
            roles: Vec::new(),
            kind: AccountKind::Personal,
        }
    );
}

#[test]
fn parse_user_ignores_fields_it_does_not_know() {
    // APIs add fields over time, and clients shouldn't break when they do.
    let json = r#"{"id": 8, "userName": "grace", "type": "personal", "avatarUrl": "/a.png"}"#;
    let user = parse_user(json);
    assert!(user.is_ok(), "{user:?}");
}

#[test]
fn parse_user_requires_id_name_and_type() {
    for (json, missing) in [
        (r#"{"userName": "grace", "type": "personal"}"#, "id"),
        (r#"{"id": 8, "type": "personal"}"#, "userName"),
        (
            r#"{"id": 8, "userName": "grace", "kind": "personal"}"#,
            "type",
        ),
    ] {
        let error = parse_user(json).expect_err(&format!("{json} has no {missing}"));
        assert!(
            error
                .to_string()
                .contains(&format!("missing field `{missing}`")),
            "unexpected error for {json}: {error}"
        );
    }
}

#[test]
fn parse_user_rejects_unknown_roles_and_account_types() {
    let json = r#"{"id": 8, "userName": "grace", "type": "personal", "roles": ["owner"]}"#;
    let error = parse_user(json).expect_err("owner isn't a role");
    assert!(
        error.to_string().contains("unknown variant `owner`"),
        "{error}"
    );

    let json = r#"{"id": 8, "userName": "grace", "type": "Personal"}"#;
    let error = parse_user(json).expect_err("account types are lowercase");
    assert!(
        error.to_string().contains("unknown variant `Personal`"),
        "{error}"
    );
}

#[test]
fn parse_user_reports_where_the_problem_is() {
    let json = "{\n  \"id\": 8,\n  \"userName\": 42,\n  \"type\": \"personal\"\n}";
    let error = parse_user(json).expect_err("userName is a number");
    assert!(error.is_data(), "a wrong type is a data error: {error}");
    assert_eq!(
        (error.line(), error.column()),
        (3, 16),
        "the error should point at the 42 on line 3: {error}"
    );
}

#[test]
fn user_to_json_uses_the_api_field_names() {
    let json = user_to_json(&ada());
    assert_eq!(
        as_value(&json),
        json!({
            "id": 7,
            "userName": "ada",
            "displayName": "Ada Lovelace",
            "emailVerified": true,
            "roles": ["admin", "editor"],
            "type": "business",
        })
    );
    assert!(
        !json.contains('\n'),
        "the API sends compact JSON, got:\n{json}"
    );
}

#[test]
fn user_to_json_leaves_out_a_missing_display_name() {
    let user = User {
        display_name: None,
        ..ada()
    };
    let value = as_value(&user_to_json(&user));
    assert_eq!(
        value.get("displayName"),
        None,
        "displayName should be left out, not null: {value}"
    );
    assert_eq!(value["userName"], json!("ada"));
}

#[test]
fn users_survive_a_round_trip() {
    let grace = User {
        id: 8,
        user_name: String::from("grace"),
        display_name: None,
        email_verified: false,
        roles: vec![Role::Viewer],
        kind: AccountKind::Personal,
    };
    for user in [ada(), grace] {
        let json = user_to_json(&user);
        assert_eq!(parse_user(&json).expect("its own JSON"), user, "{json}");
    }
}

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

#[test]
fn parse_settings_fills_in_defaults() {
    assert_eq!(
        parse_settings("{}").expect("empty settings"),
        Settings::default()
    );
    assert_eq!(
        parse_settings(r#"{"theme": "dark", "recentFiles": ["notes.md"]}"#)
            .expect("partial settings"),
        Settings {
            theme: String::from("dark"),
            recent_files: vec![String::from("notes.md")],
            ..Settings::default()
        }
    );
}

#[test]
fn parse_settings_rejects_unknown_keys_and_bad_values() {
    let error = parse_settings(r#"{"fontsize": 16}"#).expect_err("a typo in a key");
    assert!(
        error.to_string().contains("unknown field `fontsize`"),
        "{error}"
    );

    let error = parse_settings(r#"{"fontSize": 300}"#).expect_err("a u8 can't hold 300");
    assert!(error.is_data(), "{error}");
}

#[test]
fn settings_to_json_writes_a_readable_file() {
    let settings = Settings {
        theme: String::from("dark"),
        font_size: 16,
        auto_save: false,
        recent_files: vec![String::from("a.txt"), String::from("b.txt")],
    };
    let expected = r#"{
  "theme": "dark",
  "fontSize": 16,
  "autoSave": false,
  "recentFiles": [
    "a.txt",
    "b.txt"
  ]
}"#;
    assert_eq!(settings_to_json(&settings), expected);
}

// ---------------------------------------------------------------------------
// Reading any JSON
// ---------------------------------------------------------------------------

#[test]
fn read_field_follows_a_json_pointer() {
    let json = r#"{
        "owner": {"name": "Ada", "address": {"city": "London"}},
        "tags": ["math", 1843, {"x": null}],
        "a/b": true,
        "m~n": 2.5
    }"#;
    assert_eq!(
        read_field(json, "/owner/address/city").as_deref(),
        Some("London")
    );
    assert_eq!(read_field(json, "/tags/1").as_deref(), Some("1843"));
    assert_eq!(
        read_field(json, "/tags/2").as_deref(),
        Some(r#"{"x":null}"#)
    );
    assert_eq!(read_field(json, "/tags/2/x").as_deref(), Some("null"));
    // In a JSON Pointer, ~1 stands for "/" and ~0 for "~".
    assert_eq!(read_field(json, "/a~1b").as_deref(), Some("true"));
    assert_eq!(read_field(json, "/m~0n").as_deref(), Some("2.5"));
}

#[test]
fn read_field_returns_none_when_there_is_nothing_to_read() {
    let json = r#"{"owner": {"name": "Ada"}, "tags": ["math"]}"#;
    assert_eq!(read_field(json, "/owner/age"), None);
    assert_eq!(read_field(json, "/owner/name/first"), None);
    assert_eq!(read_field(json, "/tags/1"), None);
    assert_eq!(read_field("{\"owner\": ", "/owner"), None);
}
