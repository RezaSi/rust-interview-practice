use std::collections::HashSet;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Request, StatusCode, header};
use axum_challenge_2::{ADMIN_KEY, RATE_LIMIT, USER_KEY, app};
use serde_json::{Value, json};
use tower::ServiceExt;

struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    body: Value,
}

impl Reply {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|value| value.to_str().ok())
    }
}

/// Sends a request with the given headers, and a JSON body if there is one.
async fn send(
    app: &Router,
    method: &str,
    uri: &str,
    headers: &[(&str, &str)],
    body: Option<Value>,
) -> Reply {
    let mut request = Request::builder().method(method).uri(uri);
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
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
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or_else(|_| {
            panic!(
                "{method} {uri} answered {status} with a body that isn't JSON: {}",
                String::from_utf8_lossy(&bytes)
            )
        })
    };
    Reply {
        status,
        headers,
        body,
    }
}

async fn get(app: &Router, uri: &str) -> Reply {
    send(app, "GET", uri, &[], None).await
}

fn new_article(title: &str) -> Value {
    json!({"title": title, "content": "Some text.", "author": "Carol"})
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
        "{what} should say what went wrong in \"error\": {}",
        reply.body
    );
}

// ---------------------------------------------------------------------------
// The API itself
// ---------------------------------------------------------------------------

#[tokio::test]
async fn reading_articles_needs_no_key() {
    let app = app();
    let reply = get(&app, "/articles").await;
    assert_eq!(reply.status, StatusCode::OK);
    let titles: Vec<&str> = reply.body["data"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|article| article["title"].as_str().expect("a title"))
        .collect();
    assert_eq!(titles, ["Getting Started with Axum", "Middleware in Depth"]);

    let reply = get(&app, "/articles/2").await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body["data"]["author"], json!("Bob"));

    let reply = get(&app, "/articles/9").await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert_failure("GET /articles/9", &reply);
}

#[tokio::test]
async fn unknown_routes_get_a_json_404() {
    let reply = get(&app(), "/nothing/here").await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert_failure("GET /nothing/here", &reply);
}

// ---------------------------------------------------------------------------
// API keys
// ---------------------------------------------------------------------------

#[tokio::test]
async fn writing_needs_a_valid_api_key() {
    let app = app();
    for headers in [vec![], vec![("x-api-key", "not-a-key")]] {
        let reply = send(
            &app,
            "POST",
            "/articles",
            &headers,
            Some(new_article("Nope")),
        )
        .await;
        assert_eq!(
            reply.status,
            StatusCode::UNAUTHORIZED,
            "headers {headers:?}"
        );
        assert_failure("POST without a valid key", &reply);
        let reply = send(
            &app,
            "PUT",
            "/articles/1",
            &headers,
            Some(new_article("Nope")),
        )
        .await;
        assert_eq!(
            reply.status,
            StatusCode::UNAUTHORIZED,
            "headers {headers:?}"
        );
    }
    let reply = get(&app, "/articles").await;
    assert_eq!(
        reply.body["data"].as_array().map(Vec::len),
        Some(2),
        "nothing was created"
    );
}

#[tokio::test]
async fn either_key_can_create_and_update_articles() {
    let app = app();
    let reply = send(
        &app,
        "POST",
        "/articles",
        &[("x-api-key", USER_KEY)],
        Some(new_article("Third")),
    )
    .await;
    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(
        reply.body["data"],
        json!({"id": 3, "title": "Third", "content": "Some text.", "author": "Carol"})
    );
    let reply = send(
        &app,
        "PUT",
        "/articles/3",
        &[("x-api-key", ADMIN_KEY)],
        Some(new_article("Third, edited")),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body["data"]["title"], json!("Third, edited"));
}

#[tokio::test]
async fn deleting_and_stats_need_the_admin_key() {
    let app = app();
    for (method, uri) in [("DELETE", "/articles/1"), ("GET", "/admin/stats")] {
        let reply = send(&app, method, uri, &[("x-api-key", USER_KEY)], None).await;
        assert_eq!(
            reply.status,
            StatusCode::FORBIDDEN,
            "{method} {uri} with the user key"
        );
        assert_failure("the user key on an admin route", &reply);
        let reply = send(&app, method, uri, &[], None).await;
        assert_eq!(
            reply.status,
            StatusCode::UNAUTHORIZED,
            "{method} {uri} without a key"
        );
    }
    let reply = send(
        &app,
        "DELETE",
        "/articles/1",
        &[("x-api-key", ADMIN_KEY)],
        None,
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK);
    let reply = send(
        &app,
        "GET",
        "/admin/stats",
        &[("x-api-key", ADMIN_KEY)],
        None,
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body["data"], json!({"articles": 1}));
}

// ---------------------------------------------------------------------------
// Request IDs
// ---------------------------------------------------------------------------

#[tokio::test]
async fn every_response_has_a_request_id() {
    let app = app();
    let replies = [
        get(&app, "/articles").await,
        get(&app, "/articles/9").await,
        get(&app, "/nothing/here").await,
        send(&app, "POST", "/articles", &[], Some(new_article("x"))).await,
        send(
            &app,
            "GET",
            "/admin/stats",
            &[("x-api-key", USER_KEY)],
            None,
        )
        .await,
    ];
    for reply in &replies {
        assert!(
            reply
                .header("x-request-id")
                .is_some_and(|id| !id.is_empty()),
            "a {} response has no X-Request-ID",
            reply.status
        );
    }
}

#[tokio::test]
async fn generated_request_ids_are_unique() {
    let app = app();
    let mut seen = HashSet::new();
    for _ in 0..50 {
        let reply = get(&app, "/articles").await;
        let id = reply
            .header("x-request-id")
            .expect("a request ID")
            .to_string();
        assert!(seen.insert(id.clone()), "{id} was handed out twice");
    }
}

#[tokio::test]
async fn a_well_formed_incoming_request_id_is_kept() {
    let app = app();
    for id in ["abc-123", "trace_0f8e2a", "X"] {
        let reply = send(&app, "GET", "/articles", &[("x-request-id", id)], None).await;
        assert_eq!(reply.header("x-request-id"), Some(id));
    }
}

#[tokio::test]
async fn a_malformed_incoming_request_id_is_replaced() {
    let app = app();
    let too_long = "a".repeat(65);
    for id in ["has spaces", "<script>", "semi;colon", too_long.as_str()] {
        let reply = send(&app, "GET", "/articles", &[("x-request-id", id)], None).await;
        let echoed = reply.header("x-request-id").expect("a request ID");
        assert_ne!(echoed, id, "{id:?} should have been replaced");
        assert!(!echoed.is_empty());
    }
}

// ---------------------------------------------------------------------------
// Rate limiting
// ---------------------------------------------------------------------------

#[tokio::test]
async fn responses_say_how_many_requests_are_left() {
    let app = app();
    for remaining in [RATE_LIMIT - 1, RATE_LIMIT - 2, RATE_LIMIT - 3] {
        let reply = get(&app, "/articles").await;
        assert_eq!(
            reply.header("x-ratelimit-limit"),
            Some(RATE_LIMIT.to_string().as_str())
        );
        assert_eq!(
            reply.header("x-ratelimit-remaining"),
            Some(remaining.to_string().as_str())
        );
    }
}

#[tokio::test(start_paused = true)]
async fn going_over_the_limit_is_429() {
    let app = app();
    for _ in 0..RATE_LIMIT {
        assert_eq!(get(&app, "/articles").await.status, StatusCode::OK);
    }
    let reply = get(&app, "/articles").await;
    assert_eq!(reply.status, StatusCode::TOO_MANY_REQUESTS);
    assert_failure("the request over the limit", &reply);
    assert_eq!(reply.header("x-ratelimit-remaining"), Some("0"));
    assert_eq!(reply.header("retry-after"), Some("60"));
    assert!(
        reply.header("x-request-id").is_some(),
        "429s get a request ID too"
    );
}

#[tokio::test(start_paused = true)]
async fn the_limit_resets_after_a_minute() {
    let app = app();
    for _ in 0..RATE_LIMIT {
        get(&app, "/articles").await;
    }
    tokio::time::advance(Duration::from_secs(45)).await;
    let reply = get(&app, "/articles").await;
    assert_eq!(reply.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(reply.header("retry-after"), Some("15"));

    tokio::time::advance(Duration::from_secs(15)).await;
    let reply = get(&app, "/articles").await;
    assert_eq!(reply.status, StatusCode::OK, "a new minute has started");
    assert_eq!(
        reply.header("x-ratelimit-remaining"),
        Some((RATE_LIMIT - 1).to_string().as_str())
    );
}

#[tokio::test]
async fn clients_are_limited_separately() {
    let app = app();
    let first = [("x-forwarded-for", "203.0.113.7")];
    for _ in 0..RATE_LIMIT {
        send(&app, "GET", "/articles", &first, None).await;
    }
    assert_eq!(
        send(&app, "GET", "/articles", &first, None).await.status,
        StatusCode::TOO_MANY_REQUESTS
    );

    let second = [("x-forwarded-for", "198.51.100.4")];
    assert_eq!(
        send(&app, "GET", "/articles", &second, None).await.status,
        StatusCode::OK
    );
    // A proxy chain lists the client first.
    let chain = [("x-forwarded-for", "203.0.113.7, 10.0.0.1")];
    assert_eq!(
        send(&app, "GET", "/articles", &chain, None).await.status,
        StatusCode::TOO_MANY_REQUESTS
    );
}

#[tokio::test]
async fn rejected_requests_count_against_the_limit() {
    // The limiter runs before the key check, so guessing keys is limited too.
    let app = app();
    for _ in 0..RATE_LIMIT {
        let reply = send(
            &app,
            "POST",
            "/articles",
            &[("x-api-key", "guess")],
            Some(new_article("x")),
        )
        .await;
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    }
    let reply = send(
        &app,
        "POST",
        "/articles",
        &[("x-api-key", ADMIN_KEY)],
        Some(new_article("x")),
    )
    .await;
    assert_eq!(reply.status, StatusCode::TOO_MANY_REQUESTS);
}

// ---------------------------------------------------------------------------
// CORS
// ---------------------------------------------------------------------------

#[tokio::test]
async fn preflight_requests_from_allowed_origins_are_answered() {
    let app = app();
    let reply = send(
        &app,
        "OPTIONS",
        "/articles",
        &[
            ("origin", "https://example.com"),
            ("access-control-request-method", "POST"),
            ("access-control-request-headers", "content-type,x-api-key"),
        ],
        None,
    )
    .await;
    assert!(
        reply.status.is_success(),
        "a preflight needs no API key: {}",
        reply.status
    );
    assert_eq!(
        reply.header("access-control-allow-origin"),
        Some("https://example.com")
    );
    let methods = reply
        .header("access-control-allow-methods")
        .unwrap_or_default()
        .to_lowercase();
    assert!(
        methods.contains("post") && methods.contains("delete"),
        "allowed methods: {methods}"
    );
    let headers = reply
        .header("access-control-allow-headers")
        .unwrap_or_default()
        .to_lowercase();
    assert!(
        headers.contains("x-api-key") && headers.contains("content-type"),
        "allowed headers: {headers}"
    );
}

#[tokio::test]
async fn only_the_allowed_origins_get_cors_headers() {
    let app = app();
    let reply = send(
        &app,
        "GET",
        "/articles",
        &[("origin", "http://localhost:3000")],
        None,
    )
    .await;
    assert_eq!(
        reply.header("access-control-allow-origin"),
        Some("http://localhost:3000")
    );
    let exposed = reply
        .header("access-control-expose-headers")
        .unwrap_or_default()
        .to_lowercase();
    assert!(
        exposed.contains("x-request-id"),
        "pages need to read the request ID: {exposed}"
    );

    let reply = send(
        &app,
        "GET",
        "/articles",
        &[("origin", "https://evil.example")],
        None,
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.header("access-control-allow-origin"), None);
}
