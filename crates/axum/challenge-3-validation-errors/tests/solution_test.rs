use std::collections::BTreeSet;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use axum_challenge_3::app;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn send_raw(
    app: &Router,
    method: &str,
    uri: &str,
    content_type: Option<&str>,
    body: String,
) -> (StatusCode, Value) {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(content_type) = content_type {
        request = request.header(header::CONTENT_TYPE, content_type);
    }
    let request = request.body(Body::from(body)).expect("a valid request");
    let response = app
        .clone()
        .oneshot(request)
        .await
        .expect("the router never fails");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("a readable body");
    let body = serde_json::from_slice(&bytes).unwrap_or_else(|_| {
        panic!(
            "{method} {uri} answered {status} with a body that isn't JSON: {}",
            String::from_utf8_lossy(&bytes)
        )
    });
    (status, body)
}

async fn send(app: &Router, method: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    send_raw(app, method, uri, Some("application/json"), body.to_string()).await
}

async fn get(app: &Router, uri: &str) -> (StatusCode, Value) {
    send_raw(app, "GET", uri, None, String::new()).await
}

/// A valid product, with some fields replaced.
fn product(changes: Value) -> Value {
    let mut product = json!({
        "name": "Mechanical Keyboard",
        "description": "Tenkeyless, hot-swappable switches.",
        "price_cents": 8999,
        "category": "electronics",
        "sku": "KEY-10001",
        "in_stock": true,
        "tags": ["keyboard", "usb"],
    });
    for (field, value) in changes.as_object().expect("an object of changes") {
        if value.is_null() {
            product.as_object_mut().unwrap().remove(field);
        } else {
            product[field] = value.clone();
        }
    }
    product
}

/// The fields named in a validation error's details.
fn fields_in(body: &Value) -> BTreeSet<String> {
    assert_eq!(body["success"], json!(false), "{body}");
    assert!(body["error"].is_string(), "{body}");
    body["details"]
        .as_array()
        .unwrap_or_else(|| panic!("expected a list of details: {body}"))
        .iter()
        .map(|detail| {
            assert!(
                detail["message"]
                    .as_str()
                    .is_some_and(|message| !message.is_empty()),
                "every detail needs a message: {detail}"
            );
            detail["field"].as_str().expect("a field name").to_string()
        })
        .collect()
}

fn set(fields: &[&str]) -> BTreeSet<String> {
    fields.iter().map(|field| field.to_string()).collect()
}

async fn assert_invalid(app: &Router, body: Value, fields: &[&str]) {
    let (status, response) = send(app, "POST", "/products", body.clone()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "POST {body}");
    assert_eq!(fields_in(&response), set(fields), "POST {body}");
}

// ---------------------------------------------------------------------------
// Creating products
// ---------------------------------------------------------------------------

#[tokio::test]
async fn creates_a_valid_product() {
    let app = app();
    let (status, body) = send(&app, "POST", "/products", product(json!({}))).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(
        body,
        json!({"success": true, "data": {
            "id": 1, "name": "Mechanical Keyboard", "description": "Tenkeyless, hot-swappable switches.",
            "price_cents": 8999, "category": "electronics", "sku": "KEY-10001",
            "in_stock": true, "tags": ["keyboard", "usb"],
        }})
    );
    let (status, body) = send(
        &app,
        "POST",
        "/products",
        product(json!({"sku": "KEY-10002", "in_stock": null, "tags": null})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(
        (
            body["data"]["id"].clone(),
            body["data"]["in_stock"].clone(),
            body["data"]["tags"].clone()
        ),
        (json!(2), json!(false), json!([]))
    );
}

#[tokio::test]
async fn reports_every_missing_field_at_once() {
    assert_invalid(
        &app(),
        json!({}),
        &["name", "description", "price_cents", "category", "sku"],
    )
    .await;
}

#[tokio::test]
async fn measures_text_in_characters() {
    let app = app();
    // "Café" is four characters, five bytes; "é" is one character, two bytes.
    let (status, _) = send(&app, "POST", "/products", product(json!({"name": "Café"}))).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_invalid(&app, product(json!({"name": "é"})), &["name"]).await;
    assert_invalid(&app, product(json!({"name": "x".repeat(101)})), &["name"]).await;
    assert_invalid(
        &app,
        product(json!({"description": "Too short"})),
        &["description"],
    )
    .await;
    assert_invalid(
        &app,
        product(json!({"description": "ü".repeat(501)})),
        &["description"],
    )
    .await;
    let (status, _) = send(
        &app,
        "POST",
        "/products",
        product(json!({"sku": "KEY-10003", "description": "ü".repeat(500)})),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::CREATED,
        "500 characters is the limit, not 500 bytes"
    );
}

#[tokio::test]
async fn rejects_blank_text() {
    assert_invalid(
        &app(),
        product(json!({"name": "    ", "description": "            "})),
        &["name", "description"],
    )
    .await;
}

#[tokio::test]
async fn needs_a_positive_price_and_a_known_category() {
    let app = app();
    for price in [json!(0), json!(-500)] {
        assert_invalid(
            &app,
            product(json!({"price_cents": price})),
            &["price_cents"],
        )
        .await;
    }
    for category in ["toys", "Books", ""] {
        assert_invalid(&app, product(json!({"category": category})), &["category"]).await;
    }
}

#[tokio::test]
async fn checks_the_sku_format() {
    let app = app();
    for (index, sku) in ["AB-123", "PROD-12345", "ABCDE-123456"]
        .into_iter()
        .enumerate()
    {
        let (status, body) = send(
            &app,
            "POST",
            "/products",
            product(json!({"sku": sku, "name": format!("Product {index}")})),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{sku} is a valid SKU: {body}");
    }
    for sku in [
        "A-123",
        "ABCDEF-123",
        "AB-12",
        "AB-1234567",
        "prod-12345",
        "PROD12345",
        "PROD-12A45",
        "PROD-",
        "-12345",
    ] {
        assert_invalid(&app, product(json!({"sku": sku})), &["sku"]).await;
    }
}

#[tokio::test]
async fn checks_each_tag() {
    let app = app();
    let tags = json!(["ok", "x", "fine", "a-tag-that-is-far-too-long"]);
    assert_invalid(
        &app,
        product(json!({"tags": tags})),
        &["tags[1]", "tags[3]"],
    )
    .await;
    let eleven: Vec<String> = (0..11).map(|n| format!("tag{n}")).collect();
    assert_invalid(&app, product(json!({"tags": eleven})), &["tags"]).await;
}

#[tokio::test]
async fn a_body_that_cannot_be_read_is_400_without_details() {
    let app = app();
    for body in [
        String::from(r#"{"name": "Keyboard""#),
        product(json!({"price_cents": "cheap"})).to_string(),
        String::from(r#"["not", "an", "object"]"#),
    ] {
        let (status, response) = send_raw(
            &app,
            "POST",
            "/products",
            Some("application/json"),
            body.clone(),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "POST {body}");
        assert_eq!(response["success"], json!(false));
        assert!(response["error"].is_string(), "{response}");
        assert!(
            response.get("details").is_none(),
            "nothing to say per field: {response}"
        );
    }
}

#[tokio::test]
async fn a_body_that_is_not_marked_as_json_is_415() {
    let app = app();
    for content_type in [Some("text/plain"), None] {
        let (status, response) = send_raw(
            &app,
            "POST",
            "/products",
            content_type,
            product(json!({})).to_string(),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "content type {content_type:?}"
        );
        assert_eq!(response["success"], json!(false));
        assert!(response["error"].is_string(), "{response}");
    }
}

#[tokio::test]
async fn skus_are_unique() {
    let app = app();
    send(&app, "POST", "/products", product(json!({}))).await;
    let (status, body) = send(
        &app,
        "POST",
        "/products",
        product(json!({"name": "Another Keyboard"})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["success"], json!(false));
    assert!(body["error"].is_string(), "{body}");
}

// ---------------------------------------------------------------------------
// Updating and reading
// ---------------------------------------------------------------------------

#[tokio::test]
async fn updates_a_product() {
    let app = app();
    send(&app, "POST", "/products", product(json!({}))).await;
    send(
        &app,
        "POST",
        "/products",
        product(json!({"sku": "MOU-20001", "name": "Mouse"})),
    )
    .await;

    let (status, body) = send(
        &app,
        "PUT",
        "/products/1",
        product(json!({"price_cents": 7999})),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "keeping its own SKU is fine: {body}"
    );
    assert_eq!(body["data"]["price_cents"], json!(7999));

    let (status, _) = send(
        &app,
        "PUT",
        "/products/1",
        product(json!({"sku": "MOU-20001"})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "the SKU belongs to product 2");
    let (status, body) = send(
        &app,
        "PUT",
        "/products/1",
        product(json!({"price_cents": 0})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(fields_in(&body), set(&["price_cents"]));
    let (status, _) = send(
        &app,
        "PUT",
        "/products/9",
        product(json!({"sku": "NEW-30001"})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (_, body) = get(&app, "/products/1").await;
    assert_eq!(
        body["data"]["price_cents"],
        json!(7999),
        "the rejected updates changed nothing"
    );
}

#[tokio::test]
async fn gets_a_product_by_id() {
    let app = app();
    send(&app, "POST", "/products", product(json!({}))).await;
    let (status, body) = get(&app, "/products/1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["sku"], json!("KEY-10001"));
    assert_eq!(get(&app, "/products/2").await.0, StatusCode::NOT_FOUND);
    assert_eq!(get(&app, "/products/two").await.0, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn lists_and_filters_products() {
    let app = app();
    let items = [
        json!({"sku": "KEY-10001", "category": "electronics", "price_cents": 8999, "in_stock": true}),
        json!({"sku": "BOK-10001", "category": "books", "price_cents": 2500, "in_stock": true, "name": "Rust Book"}),
        json!({"sku": "BOK-10002", "category": "books", "price_cents": 4000, "in_stock": false, "name": "Go Book"}),
        json!({"sku": "LMP-10001", "category": "home", "price_cents": 1999, "in_stock": false, "name": "Lamp"}),
    ];
    for item in items {
        let (status, body) = send(&app, "POST", "/products", product(item)).await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
    }
    for (query, expected) in [
        ("", vec![1, 2, 3, 4]),
        ("?category=books", vec![2, 3]),
        ("?in_stock=false", vec![3, 4]),
        ("?category=books&in_stock=true", vec![2]),
        ("?min_price_cents=2500&max_price_cents=4000", vec![2, 3]),
        ("?category=clothing", vec![]),
    ] {
        let (status, body) = get(&app, &format!("/products{query}")).await;
        assert_eq!(status, StatusCode::OK, "GET /products{query}");
        let ids: Vec<u64> = body["data"]
            .as_array()
            .expect("a list")
            .iter()
            .map(|product| product["id"].as_u64().expect("an id"))
            .collect();
        assert_eq!(ids, expected, "GET /products{query}");
    }
}

#[tokio::test]
async fn bad_filters_are_400() {
    let app = app();
    let (status, body) = get(&app, "/products?category=toys").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(fields_in(&body), set(&["category"]));
    for query in ["?in_stock=maybe", "?min_price_cents=cheap"] {
        let (status, body) = get(&app, &format!("/products{query}")).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "GET /products{query}");
        assert_eq!(body["success"], json!(false));
    }
}

// ---------------------------------------------------------------------------
// Batches
// ---------------------------------------------------------------------------

#[tokio::test]
async fn a_batch_creates_the_valid_products_and_reports_the_rest() {
    let app = app();
    let batch = json!([
        product(json!({"sku": "KEY-10001"})),
        product(json!({"sku": "bad", "price_cents": 0})),
        product(json!({"sku": "KEY-10002", "name": "Second Keyboard"})),
        product(json!({"sku": "KEY-10001", "name": "Same SKU as the first"})),
    ]);
    let (status, body) = send(&app, "POST", "/products/bulk", batch).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["success"],
        json!(false),
        "not everything was created: {body}"
    );
    let created: Vec<(u64, &str)> = body["data"]["created"]
        .as_array()
        .expect("a list of created products")
        .iter()
        .map(|product| {
            (
                product["id"].as_u64().unwrap(),
                product["sku"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(created, [(1, "KEY-10001"), (2, "KEY-10002")]);
    let failed = body["data"]["failed"]
        .as_array()
        .expect("a list of failures");
    assert_eq!(failed.len(), 2, "{body}");
    assert_eq!(failed[0]["index"], json!(1));
    assert_eq!(
        fields_in(&json!({"success": false, "error": "", "details": failed[0]["details"]})),
        set(&["sku", "price_cents"])
    );
    assert_eq!(failed[1]["index"], json!(3));
    assert_eq!(
        fields_in(&json!({"success": false, "error": "", "details": failed[1]["details"]})),
        set(&["sku"])
    );

    let (_, body) = get(&app, "/products").await;
    assert_eq!(body["data"].as_array().map(Vec::len), Some(2));
}

#[tokio::test]
async fn a_fully_valid_batch_succeeds() {
    let app = app();
    let batch: Vec<Value> = (0..3)
        .map(|n| product(json!({"sku": format!("KEY-1000{n}")})))
        .collect();
    let (status, body) = send(&app, "POST", "/products/bulk", json!(batch)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["success"], json!(true));
    assert_eq!(body["data"]["created"].as_array().map(Vec::len), Some(3));
    assert_eq!(body["data"]["failed"], json!([]));
}

#[tokio::test]
async fn a_batch_holds_1_to_100_products() {
    let app = app();
    let too_many: Vec<Value> = (0..101)
        .map(|n| product(json!({"sku": format!("KEY-{:05}", n + 10000)})))
        .collect();
    for batch in [json!([]), json!(too_many)] {
        let (status, body) = send(&app, "POST", "/products/bulk", batch).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["success"], json!(false));
    }
    let (_, body) = get(&app, "/products").await;
    assert_eq!(body["data"], json!([]), "a rejected batch creates nothing");
}
