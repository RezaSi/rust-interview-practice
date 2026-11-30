# Hints for HTTP Authentication Middleware

## Hint 1: Looking Up a Header
The headers are a `Vec<(String, String)>`. Find the first pair whose name matches, then return its value as a `&str`. `str::eq_ignore_ascii_case` compares two strings while ignoring ASCII case, which is exactly what HTTP header names need.

## Hint 2: A Handler Is Something You Can Call
`Handler` is a boxed closure. You call it like a function: `next(request)`. You create one by boxing a closure: `Box::new(|request: &Request| Response::ok("hi"))`.

## Hint 3: Middleware Returns a New Closure
`auth_middleware` doesn't handle anything itself. It builds and returns a new handler that decides whether to call `next`. The new closure has to keep `next` alive after `auth_middleware` returns, so it needs to own it: that's what the `move` keyword is for.

## Hint 4: Comparing the Token
`request.header(AUTH_HEADER)` is an `Option<&str>`. You can compare it with `Some(VALID_TOKEN)` directly, which handles the missing-header case at the same time.

## Hint 5: Calling the Handler Only When Allowed
Decide first, call second. If you call `next(request)` before checking the token and then replace the response, the handler still ran: in a real server it might already have written to the database.

## Hint 6: The Shared Log
`logging_middleware` receives an `Arc<Mutex<Vec<String>>>`. Move it into the closure like `next`. For each request, call the next handler, then lock the mutex and push the formatted line. The lock is released when the guard goes out of scope.

## Hint 7: Routing and Building the Server
`HashMap::get` returns `Option<&Handler>`, and a `match` turns that into either the handler's response or a 404. For `setup_server`, chain the calls:

```rust
Router::new()
    .route("/hello", Box::new(|_: &Request| Response::ok("Hello!")))
    .route("/secure", auth_middleware(/* the handler for /secure */))
```
