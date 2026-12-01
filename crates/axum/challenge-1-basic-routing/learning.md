# Learning Materials for Basic Routing

## Routers and Handlers

An axum application is a `Router`: a table from paths and methods to handlers.

```rust
use axum::{Router, routing::get};

let app = Router::new()
    .route("/", get(|| async { "hello" }))
    .route("/books", get(list_books).post(create_book))
    .route("/books/{id}", get(get_book).delete(delete_book));
```

A handler is an async function. axum doesn't care about its name or argument order, only about the types: each argument is an extractor that pulls something out of the request, and the return type implements `IntoResponse`. A handler whose arguments can't all be extracted, or whose return type isn't a response, fails to compile with an error about the `Handler` trait not being implemented. Those errors are hard to read; putting `#[axum::debug_handler]` on the handler, which needs axum's `macros` feature, makes them point at the argument that's wrong.

A `Router` is also a tower `Service`: something that takes a request and returns a future of a response. That's what lets it be served by hyper, wrapped in middleware, and called directly in tests.

## Extractors

| Extractor | Gives you |
|-----------|-----------|
| `Path<T>` | path parameters, like the `{id}` in `/books/{id}` |
| `Query<T>` | the query string, deserialized into `T` |
| `Json<T>` | the body, deserialized from JSON |
| `State<S>` | the state given to `with_state` |
| `HeaderMap` | all request headers |

`Path`, `Query` and `Json` deserialize with serde, so `T` is a type that derives `Deserialize`. `Json` has to be the last argument, because reading the body consumes the request.

## Rejections

When an extractor fails, axum answers with a rejection before your handler runs: `Path<u64>` with `/books/abc` gives `400 Bad Request` with a plain-text body, and `Json<T>` gives `400` for broken JSON, `415` without a JSON content type and `422` for JSON of the wrong shape. Those defaults are reasonable, but they're not JSON, so an API with an error format of its own has to take over. The simplest way is to ask for a `Result`:

```rust
async fn create_book(body: Result<Json<NewBook>, JsonRejection>) -> Response {
    match body {
        Ok(Json(book)) => { /* ... */ }
        Err(rejection) => {
            let message = rejection.body_text(); // axum's explanation
            // answer in the API's own error format
        }
    }
}
```

For a larger API, a custom extractor that wraps `Json` and converts its rejection does the same thing once for every handler. Challenge 3 of this track builds one.

## Responses and Errors

Anything that implements `IntoResponse` can be returned: a `String`, a `StatusCode`, `Json(value)`, a tuple like `(StatusCode::CREATED, Json(book))`, and `Result<T, E>` when both `T` and `E` implement it. That last one is what makes `?` work in handlers:

```rust
struct ApiError {
    status: StatusCode,
    message: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({ "error": self.message }))).into_response()
    }
}

async fn get_book(Path(id): Path<u64>, State(db): State<Db>) -> Result<Json<Book>, ApiError> {
    let book = db.find(id).ok_or(ApiError { status: StatusCode::NOT_FOUND, message: "no such book".into() })?;
    Ok(Json(book))
}
```

Keep the error type small. A full `Response` is over a hundred bytes, and clippy warns about returning one as the error of a `Result`; a status and a message are all you need until it's time to send.

## Shared State

```rust
#[derive(Clone)]
struct AppState {
    books: Arc<Mutex<HashMap<u64, Book>>>,
}

let app = Router::new()
    .route("/books", get(list_books))
    .with_state(AppState { books: Arc::default() });

async fn list_books(State(state): State<AppState>) -> Json<Vec<Book>> {
    let books = state.books.lock().unwrap();
    Json(books.values().cloned().collect())
}
```

The state is cloned for every request, which is why it's usually a struct of `Arc`s. The lock can be a plain `std::sync::Mutex` as long as handlers don't hold it across an `.await`; if they must, use `tokio::sync::Mutex`. The compiler helps here: a `std::sync::MutexGuard` isn't `Send`, so a handler that holds one across an `.await` doesn't compile.

## Testing Without a Server

```rust
use tower::ServiceExt; // for oneshot

let response = app
    .oneshot(Request::builder().uri("/books/1").body(Body::empty())?)
    .await?;
assert_eq!(response.status(), StatusCode::OK);
let body = axum::body::to_bytes(response.into_body(), usize::MAX).await?;
```

`oneshot` sends one request through the router and returns its response, with no sockets involved. It consumes the router, so tests call it on a clone; clones share the same state.

## Coming from Go

The challenge is a port of the Gin version, so the comparison is direct:

- **Handlers.** A Gin handler takes a `*gin.Context` and pulls what it needs out of it at runtime: `c.Param("id")`, `c.ShouldBindJSON(&user)`. An axum handler declares what it needs as typed arguments, and a request that doesn't fit is rejected before the handler runs.
- **Responses.** `c.JSON(http.StatusOK, gin.H{...})` writes into the context; an axum handler returns its response as a value, which makes handlers easy to test as plain functions.
- **State.** Gin examples often keep data in package-level variables, which every test then shares. Router state in axum is created per router, so each test gets a fresh store.
- **Concurrency.** Go handlers run in goroutines and need a `sync.Mutex` around shared data, and forgetting one is a data race the compiler can't see. In Rust, shared mutable state has to be behind a `Mutex` or similar for the code to compile at all.

## Further Reading

- [axum's documentation](https://docs.rs/axum/latest/axum/), in particular [extractors](https://docs.rs/axum/latest/axum/extract/index.html) and [responses](https://docs.rs/axum/latest/axum/response/index.html)
- [axum's examples](https://github.com/tokio-rs/axum/tree/main/examples): `todos` for a CRUD API, `testing` for tests with `oneshot`, `customize-extractor-error` for rejections
- [Error handling](https://docs.rs/axum/latest/axum/error_handling/index.html), in axum's documentation
