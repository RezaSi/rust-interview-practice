use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Request, StatusCode, header};
use axum_challenge_4::{AuthConfig, Claims, Role, app, hash_password, verify_password};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde_json::{Value, json};
use tower::ServiceExt;

const SECRET: &str = "test-secret-not-for-production";
const ADMIN_PASSWORD: &str = "Admin#Pass1";
const PASSWORD: &str = "Str0ng!Pass";
const LIFETIME: Duration = Duration::from_secs(3_600);

fn config() -> AuthConfig {
    AuthConfig {
        jwt_secret: SECRET.to_string(),
        bcrypt_cost: 4,
        token_lifetime: LIFETIME,
        admin_password: ADMIN_PASSWORD.to_string(),
    }
}

struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    body: Value,
}

async fn send(
    app: &Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> Reply {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    send_request(app, request, body).await
}

async fn send_with_header(app: &Router, uri: &str, authorization: &str) -> Reply {
    let request = Request::builder()
        .method("GET")
        .uri(uri)
        .header(header::AUTHORIZATION, authorization);
    send_request(app, request, None).await
}

async fn send_request(
    app: &Router,
    request: axum::http::request::Builder,
    body: Option<Value>,
) -> Reply {
    let request = match body {
        Some(json) => request
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json.to_string())),
        None => request.body(Body::empty()),
    }
    .expect("a valid request");
    let response = app
        .clone()
        .oneshot(request)
        .await
        .expect("the router never fails");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("a readable body");
    let body = serde_json::from_slice(&bytes).unwrap_or_else(|_| {
        panic!(
            "a {status} response with a body that isn't JSON: {}",
            String::from_utf8_lossy(&bytes)
        )
    });
    Reply {
        status,
        headers,
        body,
    }
}

async fn register(app: &Router, username: &str, email: &str, password: &str) -> Reply {
    let body = json!({"username": username, "email": email, "password": password});
    send(app, "POST", "/auth/register", None, Some(body)).await
}

/// Logs in and returns the token.
async fn login(app: &Router, username: &str, password: &str) -> String {
    let reply = send(
        app,
        "POST",
        "/auth/login",
        None,
        Some(json!({"username": username, "password": password})),
    )
    .await;
    assert_eq!(
        reply.status,
        StatusCode::OK,
        "logging in as {username}: {}",
        reply.body
    );
    reply.body["data"]["token"]
        .as_str()
        .expect("a token")
        .to_string()
}

/// Registers `name` and logs them in.
async fn new_user(app: &Router, name: &str) -> String {
    let reply = register(app, name, &format!("{name}@example.com"), PASSWORD).await;
    assert_eq!(
        reply.status,
        StatusCode::CREATED,
        "registering {name}: {}",
        reply.body
    );
    login(app, name, PASSWORD).await
}

fn decode(token: &str) -> Claims {
    let key = DecodingKey::from_secret(SECRET.as_bytes()).expect("a key");
    jsonwebtoken::decode::<Claims>(token, &key, &Validation::new(Algorithm::HS256))
        .unwrap_or_else(|error| {
            panic!("the token doesn't verify with the configured secret: {error}")
        })
        .claims
}

fn forge(claims: &Claims, secret: &str) -> String {
    let key = EncodingKey::from_secret(secret.as_bytes()).expect("a key");
    jsonwebtoken::encode(&Header::new(Algorithm::HS256), claims, &key).expect("a token")
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("a clock after 1970")
        .as_secs()
}

fn assert_failure(what: &str, reply: &Reply) {
    assert_eq!(
        reply.body["success"],
        json!(false),
        "{what}: {}",
        reply.body
    );
    assert!(
        reply.body["error"]
            .as_str()
            .is_some_and(|error| !error.is_empty()),
        "{what} should say what went wrong: {}",
        reply.body
    );
}

fn assert_unauthenticated(what: &str, reply: &Reply) {
    assert_eq!(
        reply.status,
        StatusCode::UNAUTHORIZED,
        "{what}: {}",
        reply.body
    );
    assert_failure(what, reply);
    assert_eq!(
        reply
            .headers
            .get(header::WWW_AUTHENTICATE)
            .and_then(|value| value.to_str().ok()),
        Some("Bearer"),
        "{what}: a 401 should say which scheme to use"
    );
}

// ---------------------------------------------------------------------------
// Passwords
// ---------------------------------------------------------------------------

#[test]
fn passwords_are_hashed_with_bcrypt_and_salted() {
    let first = hash_password(PASSWORD, 4);
    let second = hash_password(PASSWORD, 4);
    assert!(first.starts_with("$2"), "not a bcrypt hash: {first}");
    assert!(!first.contains(PASSWORD));
    assert_ne!(first, second, "every hash should get its own salt");
    assert!(verify_password(PASSWORD, &first) && verify_password(PASSWORD, &second));
    assert!(!verify_password("Str0ng!Pas", &first));
    assert!(!verify_password(PASSWORD, "not a hash"));
}

// ---------------------------------------------------------------------------
// Registering and logging in
// ---------------------------------------------------------------------------

#[tokio::test]
async fn health_is_public() {
    let reply = send(&app(config()), "GET", "/health", None, None).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body["success"], json!(true));
}

#[tokio::test]
async fn registers_a_user() {
    let app = app(config());
    let reply = register(&app, "ada", "ada@example.com", PASSWORD).await;
    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(
        reply.body,
        json!({"success": true, "data": {"id": 2, "username": "ada", "email": "ada@example.com", "role": "user"}})
    );
    let text = reply.body.to_string();
    assert!(
        !text.contains(PASSWORD) && !text.contains("$2"),
        "no password or hash in responses: {text}"
    );
}

#[tokio::test]
async fn registration_checks_the_username_email_and_password() {
    let app = app(config());
    let long = format!("{}aA1!", "x".repeat(70));
    for (username, email, password, what) in [
        ("ab", "ab@example.com", PASSWORD, "a two-letter username"),
        (
            "has space",
            "s@example.com",
            PASSWORD,
            "a username with a space",
        ),
        (
            "twenty_one_characters",
            "t@example.com",
            PASSWORD,
            "a 21-character username",
        ),
        ("grace", "grace.example.com", PASSWORD, "an email without @"),
        (
            "grace",
            "grace@example",
            PASSWORD,
            "an email domain without a dot",
        ),
        ("grace", "grace@example.com", "Sh0rt!", "a short password"),
        (
            "grace",
            "grace@example.com",
            "nouppercase1!",
            "no uppercase letter",
        ),
        (
            "grace",
            "grace@example.com",
            "NOLOWERCASE1!",
            "no lowercase letter",
        ),
        ("grace", "grace@example.com", "NoDigits!!", "no digit"),
        ("grace", "grace@example.com", "NoSymbol123", "no symbol"),
        (
            "grace",
            "grace@example.com",
            long.as_str(),
            "a password over 72 bytes",
        ),
    ] {
        let reply = register(&app, username, email, password).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{what}");
        assert_failure(what, &reply);
    }
    let reply = send(
        &app,
        "POST",
        "/auth/register",
        None,
        Some(json!({"username": "grace"})),
    )
    .await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST, "missing fields");
}

#[tokio::test]
async fn usernames_and_emails_are_unique_ignoring_case() {
    let app = app(config());
    assert_eq!(
        register(&app, "ada", "ada@example.com", PASSWORD)
            .await
            .status,
        StatusCode::CREATED
    );
    for (username, email) in [
        ("ADA", "other@example.com"),
        ("other", "Ada@Example.com"),
        ("Admin", "x@example.com"),
    ] {
        let reply = register(&app, username, email, PASSWORD).await;
        assert_eq!(reply.status, StatusCode::CONFLICT, "{username} / {email}");
        assert_failure("a duplicate", &reply);
    }
}

#[tokio::test]
async fn login_returns_a_signed_token() {
    let app = app(config());
    register(&app, "ada", "ada@example.com", PASSWORD).await;
    let reply = send(
        &app,
        "POST",
        "/auth/login",
        None,
        Some(json!({"username": "ada", "password": PASSWORD})),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(
        reply.body["data"]["user"],
        json!({"id": 2, "username": "ada", "email": "ada@example.com", "role": "user"})
    );
    let claims = decode(reply.body["data"]["token"].as_str().expect("a token"));
    assert_eq!((claims.sub.as_str(), claims.role), ("2", Role::User));
    assert_eq!(
        claims.exp - claims.iat,
        LIFETIME.as_secs(),
        "the token lasts token_lifetime"
    );
    assert!(claims.iat.abs_diff(now()) <= 5, "issued now");
}

#[tokio::test]
async fn the_admin_account_exists_from_the_start() {
    let app = app(config());
    let claims = decode(&login(&app, "admin", ADMIN_PASSWORD).await);
    assert_eq!((claims.sub.as_str(), claims.role), ("1", Role::Admin));
}

#[tokio::test]
async fn login_fails_the_same_way_for_unknown_users_and_wrong_passwords() {
    let app = app(config());
    register(&app, "ada", "ada@example.com", PASSWORD).await;
    let wrong_password = send(
        &app,
        "POST",
        "/auth/login",
        None,
        Some(json!({"username": "ada", "password": "Wr0ng!Pass"})),
    )
    .await;
    let unknown_user = send(
        &app,
        "POST",
        "/auth/login",
        None,
        Some(json!({"username": "nobody", "password": PASSWORD})),
    )
    .await;
    for reply in [&wrong_password, &unknown_user] {
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
        assert_failure("a failed login", reply);
    }
    assert_eq!(
        wrong_password.body, unknown_user.body,
        "the answer shouldn't reveal whether the username exists"
    );
}

// ---------------------------------------------------------------------------
// Tokens
// ---------------------------------------------------------------------------

#[tokio::test]
async fn the_profile_needs_a_token() {
    let app = app(config());
    assert_unauthenticated(
        "no Authorization header",
        &send(&app, "GET", "/profile", None, None).await,
    );
    for authorization in [
        "Bearer",
        "Bearer ",
        "Token abc",
        "Basic YWRhOnB3",
        "Bearer not.a.jwt",
    ] {
        let reply = send_with_header(&app, "/profile", authorization).await;
        assert_unauthenticated(authorization, &reply);
    }
}

#[tokio::test]
async fn the_profile_is_the_current_user() {
    let app = app(config());
    let token = new_user(&app, "ada").await;
    let reply = send(&app, "GET", "/profile", Some(&token), None).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(
        reply.body["data"],
        json!({"id": 2, "username": "ada", "email": "ada@example.com", "role": "user"})
    );
}

#[tokio::test]
async fn tokens_signed_with_another_secret_are_rejected() {
    let app = app(config());
    new_user(&app, "ada").await;
    let claims = Claims {
        sub: String::from("1"),
        role: Role::Admin,
        iat: now(),
        exp: now() + 3_600,
    };
    let forged = forge(&claims, "a-guessed-secret");
    assert_unauthenticated(
        "a forged admin token",
        &send(&app, "GET", "/admin/users", Some(&forged), None).await,
    );
}

#[tokio::test]
async fn expired_tokens_are_rejected() {
    let app = app(config());
    new_user(&app, "ada").await;
    let claims = Claims {
        sub: String::from("2"),
        role: Role::User,
        iat: now() - 7_200,
        exp: now() - 3_600,
    };
    let expired = forge(&claims, SECRET);
    assert_unauthenticated(
        "an expired token",
        &send(&app, "GET", "/profile", Some(&expired), None).await,
    );
}

#[tokio::test]
async fn tokens_for_users_that_do_not_exist_are_rejected() {
    let app = app(config());
    let claims = Claims {
        sub: String::from("99"),
        role: Role::User,
        iat: now(),
        exp: now() + 3_600,
    };
    let token = forge(&claims, SECRET);
    assert_unauthenticated(
        "a token for user 99",
        &send(&app, "GET", "/profile", Some(&token), None).await,
    );
}

#[tokio::test]
async fn refreshing_gives_a_new_token_that_works() {
    let app = app(config());
    let token = new_user(&app, "ada").await;
    let reply = send(&app, "POST", "/auth/refresh", Some(&token), None).await;
    assert_eq!(reply.status, StatusCode::OK);
    let fresh = reply.body["data"]["token"]
        .as_str()
        .expect("a token")
        .to_string();
    let (old, new) = (decode(&token), decode(&fresh));
    assert_eq!(new.sub, "2");
    assert!(new.exp >= old.exp);
    assert_eq!(
        send(&app, "GET", "/profile", Some(&fresh), None)
            .await
            .status,
        StatusCode::OK
    );
    assert_unauthenticated(
        "refresh without a token",
        &send(&app, "POST", "/auth/refresh", None, None).await,
    );
}

#[tokio::test]
async fn users_can_change_their_email() {
    let app = app(config());
    let token = new_user(&app, "ada").await;
    new_user(&app, "grace").await;
    let reply = send(
        &app,
        "PUT",
        "/profile",
        Some(&token),
        Some(json!({"email": "ada@lovelace.org"})),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body["data"]["email"], json!("ada@lovelace.org"));
    let reply = send(
        &app,
        "PUT",
        "/profile",
        Some(&token),
        Some(json!({"email": "not-an-email"})),
    )
    .await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    let reply = send(
        &app,
        "PUT",
        "/profile",
        Some(&token),
        Some(json!({"email": "grace@example.com"})),
    )
    .await;
    assert_eq!(reply.status, StatusCode::CONFLICT);
    let reply = send(
        &app,
        "PUT",
        "/profile",
        Some(&token),
        Some(json!({"email": "ADA@lovelace.org"})),
    )
    .await;
    assert_eq!(
        reply.status,
        StatusCode::OK,
        "changing the case of your own email isn't a conflict"
    );
}

// ---------------------------------------------------------------------------
// Roles
// ---------------------------------------------------------------------------

#[tokio::test]
async fn admins_can_list_users() {
    let app = app(config());
    new_user(&app, "ada").await;
    let admin = login(&app, "admin", ADMIN_PASSWORD).await;
    let reply = send(&app, "GET", "/admin/users", Some(&admin), None).await;
    assert_eq!(reply.status, StatusCode::OK);
    let names: Vec<&str> = reply.body["data"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|user| user["username"].as_str().expect("a username"))
        .collect();
    assert_eq!(names, ["admin", "ada"]);
    assert!(
        !reply.body.to_string().contains("$2"),
        "no hashes in responses"
    );
}

#[tokio::test]
async fn regular_users_cannot_use_admin_routes() {
    let app = app(config());
    let token = new_user(&app, "ada").await;
    for (method, uri, body) in [
        ("GET", "/admin/users", None),
        ("PUT", "/admin/users/2/role", Some(json!({"role": "admin"}))),
    ] {
        let reply = send(&app, method, uri, Some(&token), body).await;
        assert_eq!(reply.status, StatusCode::FORBIDDEN, "{method} {uri}");
        assert_failure("a user on an admin route", &reply);
    }
    assert_unauthenticated(
        "an admin route without a token",
        &send(&app, "GET", "/admin/users", None, None).await,
    );
}

#[tokio::test]
async fn admins_can_change_roles() {
    let app = app(config());
    let ada = new_user(&app, "ada").await;
    let admin = login(&app, "admin", ADMIN_PASSWORD).await;
    let reply = send(
        &app,
        "PUT",
        "/admin/users/2/role",
        Some(&admin),
        Some(json!({"role": "admin"})),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body["data"]["role"], json!("admin"));
    // Ada's token still says "user", but what counts is her role now.
    assert_eq!(
        send(&app, "GET", "/admin/users", Some(&ada), None)
            .await
            .status,
        StatusCode::OK
    );
}

#[tokio::test]
async fn a_demotion_takes_effect_immediately() {
    let app = app(config());
    let ada = new_user(&app, "ada").await;
    let admin = login(&app, "admin", ADMIN_PASSWORD).await;
    send(
        &app,
        "PUT",
        "/admin/users/2/role",
        Some(&admin),
        Some(json!({"role": "admin"})),
    )
    .await;
    let ada_as_admin = login(&app, "ada", PASSWORD).await;
    assert_eq!(decode(&ada_as_admin).role, Role::Admin);
    send(
        &app,
        "PUT",
        "/admin/users/2/role",
        Some(&admin),
        Some(json!({"role": "user"})),
    )
    .await;
    for token in [&ada, &ada_as_admin] {
        let reply = send(&app, "GET", "/admin/users", Some(token), None).await;
        assert_eq!(
            reply.status,
            StatusCode::FORBIDDEN,
            "a token issued while ada was an admin no longer works for admin routes"
        );
    }
}

#[tokio::test]
async fn bad_role_changes_are_rejected() {
    let app = app(config());
    new_user(&app, "ada").await;
    let admin = login(&app, "admin", ADMIN_PASSWORD).await;
    let reply = send(
        &app,
        "PUT",
        "/admin/users/2/role",
        Some(&admin),
        Some(json!({"role": "superuser"})),
    )
    .await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST, "not a role");
    let reply = send(
        &app,
        "PUT",
        "/admin/users/99/role",
        Some(&admin),
        Some(json!({"role": "admin"})),
    )
    .await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    let reply = send(
        &app,
        "PUT",
        "/admin/users/1/role",
        Some(&admin),
        Some(json!({"role": "user"})),
    )
    .await;
    assert_eq!(
        reply.status,
        StatusCode::BAD_REQUEST,
        "an admin can't demote themselves and leave nobody in charge"
    );
    assert_eq!(
        send(&app, "GET", "/admin/users", Some(&admin), None)
            .await
            .status,
        StatusCode::OK
    );
}
