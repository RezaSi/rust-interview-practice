[View the Scoreboard](SCOREBOARD.md)

# Challenge 5: HTTP Authentication Middleware

## Problem Statement

Implement a middleware that checks every request for an authentication token. If the token is valid, the request goes on to the next handler. If it isn't, the middleware answers `401 Unauthorized` itself and the handler never runs.

The standard library has no HTTP server, so this challenge uses small `Request` and `Response` types instead of a framework. That keeps the focus on the idea frameworks are built on: a handler is a function from a request to a response, and a middleware is a function that takes a handler and returns a new one. In Rust that means closures, trait objects and ownership of captured values.

Once the auth middleware works, write a logging middleware too and see why the order you stack them in matters.

## Types and Function Signatures

```rust
pub const AUTH_HEADER: &str = "X-Auth-Token";
pub const VALID_TOKEN: &str = "secret";

pub struct Request { pub method: String, pub path: String, /* headers */ }
impl Request {
    pub fn new(method: &str, path: &str) -> Self                 // provided
    pub fn with_header(self, name: &str, value: &str) -> Self    // provided
    pub fn header(&self, name: &str) -> Option<&str>
}

pub struct Response { pub status: u16, pub body: String }
// Response::ok(body), Response::unauthorized() and Response::not_found() are provided

pub type Handler = Box<dyn Fn(&Request) -> Response + Send + Sync>;

pub fn auth_middleware(next: Handler) -> Handler
pub fn logging_middleware(next: Handler, log: Arc<Mutex<Vec<String>>>) -> Handler

pub struct Router { /* routes */ }
impl Router {
    pub fn new() -> Self                                         // provided
    pub fn route(self, path: &str, handler: Handler) -> Self
    pub fn handle(&self, request: &Request) -> Response
}

pub fn setup_server() -> Router
```

## Requirements

1. `Request::header` returns the value of the first header with the given name. Header names are case-insensitive (`x-auth-token` and `X-Auth-Token` are the same header); values are compared exactly.
2. `auth_middleware` lets a request through only when its `X-Auth-Token` header is exactly `secret`. Otherwise it returns `Response::unauthorized()` (status 401, empty body) **without calling the wrapped handler**.
3. `logging_middleware` calls the wrapped handler and then appends `"<METHOD> <path> <status>"` to the shared log, for example `"GET /secure 401"`.
4. `Router::route` registers a handler for an exact path and returns the router, so calls can be chained. `Router::handle` calls the handler for the request's path regardless of the method, or returns `Response::not_found()`.
5. `setup_server` builds a router with two routes:
   - `/hello` returns `200` with the body `Hello!` to anyone
   - `/secure` returns `200` with the body `You are authorized!`, wrapped in `auth_middleware`

## Examples

```rust
let server = setup_server();

server.handle(&Request::new("GET", "/hello"));
// Response { status: 200, body: "Hello!" }

server.handle(&Request::new("GET", "/secure"));
// Response { status: 401, body: "" }

server.handle(&Request::new("GET", "/secure").with_header("X-Auth-Token", "secret"));
// Response { status: 200, body: "You are authorized!" }

server.handle(&Request::new("GET", "/missing"));
// Response { status: 404, body: "Not Found" }
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 5` from the repository root. It copies the starter code to `challenge-5/submissions/<your-username>/solution.rs`.
- **Implement** the functions and methods marked with `todo!()`.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-5/submissions/<your-username>
cargo test
```

Or from the `challenge-5/` directory:

```bash
./run_tests.sh <your-username>
```
