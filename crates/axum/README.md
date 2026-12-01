# Axum Challenges

Axum is the web framework from the Tokio project, and one of the most used in Rust. It's a thin layer over tower and hyper: handlers are async functions, extractors pull typed data out of requests, and middleware is any tower layer. These four challenges build REST APIs the way the Gin track of the Go repository does, from routing a CRUD API to authentication with JWTs, and test them by calling the router directly, without starting a server.

## Challenge Overview

### [Challenge 1: Basic Routing](./challenge-1-basic-routing/)
**Difficulty:** Beginner | **Time:** 45-60 min

Build a user management API: routes for every HTTP method, path and query parameters, JSON bodies, an in-memory store shared between handlers, and one JSON shape for every response.

**Topics:** `Router`, handlers, `Path`, `Query`, `Json`, `State`, `IntoResponse`, extractor rejections

### [Challenge 2: Middleware](./challenge-2-middleware/)
**Difficulty:** Intermediate | **Time:** 60-90 min

Add request IDs, API keys, per-client rate limiting and CORS to an articles API, and get the order of the layers right.

**Topics:** `middleware::from_fn`, layer order, `route_layer`, tower-http's `CorsLayer`, rate limiting with a controllable clock

### [Challenge 3: Validation and Errors](./challenge-3-validation-errors/)
**Difficulty:** Intermediate | **Time:** 75-90 min

Validate a product catalog's input field by field, report every problem at once, give each kind of failure its own status code, and process batches where some items fail.

**Topics:** parse, don't validate; error enums with `IntoResponse`; custom extractors with `FromRequest`; partial success

### [Challenge 4: Authentication](./challenge-4-authentication/)
**Difficulty:** Advanced | **Time:** 90-120 min

Register users with bcrypt-hashed passwords, issue and verify JWTs, protect routes with an extractor, and authorize by role, checked against the user's current role rather than the token.

**Topics:** bcrypt, jsonwebtoken, `FromRequestParts`, `401` versus `403`, not leaking which accounts exist

## Learning Path

```
Challenge 1: Basic Routing
        ↓
Challenge 2: Middleware
        ↓
Challenge 3: Validation and Errors
        ↓
Challenge 4: Authentication
```

The challenges are best done in order. The [tokio track](../tokio/) and the [serde track](../serde/) cover what axum is built on, and are worth doing first if async Rust or serde's attributes are new to you.

## Working on a Challenge

```bash
./create_submission.sh crates/axum/challenge-1-basic-routing
cd crates/axum/challenge-1-basic-routing/submissions/<your-username>
cargo test
```

The first build compiles axum and its dependencies, which takes a minute or two. When the tests pass, open a pull request that adds only your `solution.rs`, the same as for the classic challenges.

## Patterns You'll Use Throughout

### Handlers Declare What They Need

```rust
async fn update_user(
    State(store): State<Store>,
    Path(id): Path<u64>,
    Json(input): Json<UserInput>,
) -> Result<Json<User>, ApiError> {
    // ...
}
```

Each argument is an extractor, and a request that doesn't fit is rejected before the handler runs.

### One Error Type for the Whole API

```rust
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status(), Json(self.body())).into_response()
    }
}
```

Handlers return `Result<_, ApiError>` and use `?`; the status code and the error's JSON shape live in one place.

### Testing Without a Server

```rust
use tower::ServiceExt;

let response = app()
    .oneshot(Request::get("/users/1").body(Body::empty())?)
    .await?;
assert_eq!(response.status(), StatusCode::OK);
```

## Coming from Go

The challenges port the Gin track, so the comparison is close: a Gin handler pulls values out of a `*gin.Context` at runtime, while an axum handler declares them as typed arguments; Gin middleware calls `c.Next()`, axum middleware awaits `next.run(request)`; Gin's `c.Set` and `c.Get` become typed request extensions or extractors. Every challenge's `learning.md` has a "Coming from Go" section on the parts it covers.

## Resources

- [axum's documentation](https://docs.rs/axum) and [examples](https://github.com/tokio-rs/axum/tree/main/examples)
- [tower-http](https://docs.rs/tower-http/latest/tower_http/), the middleware most axum services use
- [The Tokio tutorial](https://tokio.rs/tokio/tutorial), for the async runtime underneath
