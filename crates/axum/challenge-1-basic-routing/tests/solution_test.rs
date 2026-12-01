use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use axum_challenge_1::app;
use serde_json::{Value, json};
use tower::ServiceExt;

/// Sends one request to the app and returns the status and the JSON body.
async fn send(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let request = Request::builder().method(method).uri(uri);
    let request = match body {
        Some(json) => request
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json.to_string())),
        None => request.body(Body::empty()),
    };
    respond(app, request.expect("a valid request")).await
}

/// Sends a request with a raw body and content type.
async fn send_raw(
    app: &Router,
    method: &str,
    uri: &str,
    content_type: &str,
    body: &str,
) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::CONTENT_TYPE, content_type)
        .body(Body::from(body.to_string()))
        .expect("a valid request");
    respond(app, request).await
}

async fn respond(app: &Router, request: Request<Body>) -> (StatusCode, Value) {
    let what = format!("{} {}", request.method(), request.uri());
    let response = app
        .clone()
        .oneshot(request)
        .await
        .expect("the router never fails");
    let status = response.status();
    let is_json = response
        .headers()
        .get(header::CONTENT_TYPE)
        .is_some_and(|value| value.as_bytes().starts_with(b"application/json"));
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("a readable body");
    assert!(
        is_json,
        "{what} answered {status} without a JSON content type: {}",
        String::from_utf8_lossy(&bytes)
    );
    let body = serde_json::from_slice(&bytes).unwrap_or_else(|_| {
        panic!(
            "{what} answered {status} with a body that isn't JSON: {}",
            String::from_utf8_lossy(&bytes)
        )
    });
    (status, body)
}

fn assert_failure(what: &str, body: &Value) {
    assert_eq!(body["success"], json!(false), "{what}: {body}");
    assert!(
        body["error"]
            .as_str()
            .is_some_and(|error| !error.is_empty()),
        "{what} should say what went wrong in \"error\": {body}"
    );
    assert!(
        body.get("data").is_none(),
        "{what} shouldn't have data: {body}"
    );
}

fn names(users: &Value) -> Vec<&str> {
    users
        .as_array()
        .unwrap_or_else(|| panic!("expected a list of users, got {users}"))
        .iter()
        .map(|user| user["name"].as_str().expect("a name"))
        .collect()
}

#[tokio::test]
async fn lists_the_sample_users() {
    let app = app();
    let (status, body) = send(&app, "GET", "/users", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["success"], json!(true));
    assert_eq!(
        body["data"],
        json!([
            {"id": 1, "name": "John Doe", "email": "john@example.com", "age": 30},
            {"id": 2, "name": "Jane Smith", "email": "jane@example.com", "age": 25},
            {"id": 3, "name": "Bob Wilson", "email": "bob@example.com", "age": 35},
        ])
    );
    assert!(body.get("error").is_none(), "{body}");
}

#[tokio::test]
async fn gets_a_user_by_id() {
    let (status, body) = send(&app(), "GET", "/users/2", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({"success": true, "data": {"id": 2, "name": "Jane Smith", "email": "jane@example.com", "age": 25}})
    );
}

#[tokio::test]
async fn getting_a_user_that_does_not_exist_is_404() {
    let (status, body) = send(&app(), "GET", "/users/99", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_failure("GET /users/99", &body);
}

#[tokio::test]
async fn getting_a_user_with_a_bad_id_is_400() {
    let app = app();
    for uri in ["/users/abc", "/users/-1", "/users/1.5"] {
        let (status, body) = send(&app, "GET", uri, None).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "GET {uri}");
        assert_failure(uri, &body);
    }
}

#[tokio::test]
async fn creates_a_user() {
    let app = app();
    let alice = json!({"name": "Alice Johnson", "email": "alice@example.com", "age": 28});
    let (status, body) = send(&app, "POST", "/users", Some(alice)).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(
        body,
        json!({"success": true, "data": {"id": 4, "name": "Alice Johnson", "email": "alice@example.com", "age": 28}})
    );
    let (status, body) = send(&app, "GET", "/users/4", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["name"], json!("Alice Johnson"));
}

#[tokio::test]
async fn ids_are_never_reused() {
    let app = app();
    let user = |name: &str| json!({"name": name, "email": "x@example.com", "age": 40});
    let (_, first) = send(&app, "POST", "/users", Some(user("First"))).await;
    let (_, second) = send(&app, "POST", "/users", Some(user("Second"))).await;
    assert_eq!(
        (first["data"]["id"].clone(), second["data"]["id"].clone()),
        (json!(4), json!(5))
    );
    send(&app, "DELETE", "/users/5", None).await;
    let (_, third) = send(&app, "POST", "/users", Some(user("Third"))).await;
    assert_eq!(
        third["data"]["id"],
        json!(6),
        "a deleted user's id isn't handed out again"
    );
}

#[tokio::test]
async fn creating_a_user_from_bad_json_is_400() {
    let app = app();
    for body in [
        r#"{"name": "Alice", "email": "alice@example.com""#,
        r#"{"name": "Alice", "email": "alice@example.com"}"#,
        r#"{"name": "Alice", "email": "alice@example.com", "age": "old"}"#,
        r#"{"name": "Alice", "email": "alice@example.com", "age": -5}"#,
    ] {
        let (status, response) = send_raw(&app, "POST", "/users", "application/json", body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "POST {body}");
        assert_failure(body, &response);
    }
    let (_, body) = send(&app, "GET", "/users", None).await;
    assert_eq!(
        names(&body["data"]).len(),
        3,
        "nothing should have been created"
    );
}

#[tokio::test]
async fn creating_an_invalid_user_is_400() {
    let app = app();
    for user in [
        json!({"name": "", "email": "alice@example.com", "age": 28}),
        json!({"name": "   ", "email": "alice@example.com", "age": 28}),
        json!({"name": "Alice", "email": "alice.example.com", "age": 28}),
        json!({"name": "Alice", "email": "alice@example.com", "age": 151}),
    ] {
        let (status, body) = send(&app, "POST", "/users", Some(user.clone())).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "POST {user}");
        assert_failure(&user.to_string(), &body);
    }
}

#[tokio::test]
async fn updates_a_user() {
    let app = app();
    let changes = json!({"name": "John Updated", "email": "john.updated@example.com", "age": 31});
    let (status, body) = send(&app, "PUT", "/users/1", Some(changes)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["data"],
        json!({"id": 1, "name": "John Updated", "email": "john.updated@example.com", "age": 31})
    );
    let (_, body) = send(&app, "GET", "/users/1", None).await;
    assert_eq!(body["data"]["name"], json!("John Updated"));
}

#[tokio::test]
async fn updating_needs_an_existing_user_and_valid_data() {
    let app = app();
    let valid = json!({"name": "Nobody", "email": "nobody@example.com", "age": 20});
    let (status, body) = send(&app, "PUT", "/users/99", Some(valid)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_failure("PUT /users/99", &body);

    let invalid = json!({"name": "John", "email": "no-at-sign", "age": 30});
    let (status, body) = send(&app, "PUT", "/users/1", Some(invalid)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_failure("PUT with a bad email", &body);
    let (_, body) = send(&app, "GET", "/users/1", None).await;
    assert_eq!(
        body["data"]["email"],
        json!("john@example.com"),
        "a rejected update changes nothing"
    );
}

#[tokio::test]
async fn deletes_a_user() {
    let app = app();
    let (status, body) = send(&app, "DELETE", "/users/3", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["success"], json!(true));
    assert!(
        body["message"].is_string(),
        "say what happened in \"message\": {body}"
    );
    let (status, _) = send(&app, "GET", "/users/3", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, body) = send(&app, "DELETE", "/users/3", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "it's already gone");
    assert_failure("DELETE /users/3 twice", &body);
}

#[tokio::test]
async fn searches_names_ignoring_case() {
    let app = app();
    for (query, expected) in [
        ("john", vec!["John Doe"]),
        ("SMITH", vec!["Jane Smith"]),
        ("o", vec!["John Doe", "Bob Wilson"]),
        ("zz", vec![]),
    ] {
        let (status, body) = send(&app, "GET", &format!("/users/search?name={query}"), None).await;
        assert_eq!(status, StatusCode::OK, "search for {query}");
        assert_eq!(names(&body["data"]), expected, "search for {query}");
    }
}

#[tokio::test]
async fn searching_without_a_name_is_400() {
    let app = app();
    for uri in [
        "/users/search",
        "/users/search?name=",
        "/users/search?age=30",
    ] {
        let (status, body) = send(&app, "GET", uri, None).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "GET {uri}");
        assert_failure(uri, &body);
    }
}

#[tokio::test]
async fn every_app_has_a_store_of_its_own() {
    let first = app();
    let second = app();
    let user = json!({"name": "Only In First", "email": "first@example.com", "age": 50});
    send(&first, "POST", "/users", Some(user)).await;
    let (_, body) = send(&second, "GET", "/users", None).await;
    assert_eq!(
        names(&body["data"]),
        ["John Doe", "Jane Smith", "Bob Wilson"]
    );
}
