# Hints for Basic Routing

## Hint 1: The Router
`Router::new().route(path, method_router)` adds a route, and `get(handler).post(other)` puts several methods on one path. Path parameters are written `/users/{id}`. A fixed segment wins over a parameter, so `/users/search` and `/users/{id}` can live side by side.

## Hint 2: Shared State
Keep the users in a struct behind `Arc<Mutex<...>>`, create it inside `app()`, and attach it with `.with_state(store)`. Handlers get it with a `State(store): State<Shared>` argument. A `std::sync::Mutex` is fine as long as no handler holds the lock across an `.await`, and these handlers don't need to await anything. A `BTreeMap<u64, User>` keeps users in id order for free, and a separate `next_id` counter keeps ids from being reused.

## Hint 3: Handlers Are Async Functions
A handler takes extractors as arguments, such as `State`, `Path<String>`, `Query<T>` or `Json<T>`, and returns anything that implements `IntoResponse`. A tuple `(StatusCode, Json(body))` sets the status and serializes the body as JSON with the right content type.

## Hint 4: Errors in Your Own Shape
When an extractor can't do its job, axum answers on its own, in plain text. `Path<u64>` with `/users/abc` gives a 400 that isn't JSON. Take the id as `Path<String>` and parse it yourself, and take the body as `Result<Json<UserInput>, JsonRejection>`, so a bad body reaches your handler as an `Err` you can answer the way the API needs.

## Hint 5: One Error Type
Write a small error type, a status code and a message, and implement `IntoResponse` for it to produce the error JSON. Handlers can then return `Result<Response, ApiError>` and use `?` on everything that can fail: parsing the id, validating the body, finding the user.

## Hint 6: Searching
`Query<Search>` with `struct Search { name: Option<String> }` turns a missing parameter into `None` instead of a rejection. Compare lowercased copies of both strings to ignore case.
