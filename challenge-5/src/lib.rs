use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// The header that carries the authentication token.
pub const AUTH_HEADER: &str = "X-Auth-Token";

/// The only token the server accepts.
pub const VALID_TOKEN: &str = "secret";

/// A minimal HTTP request.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub method: String,
    pub path: String,
    headers: Vec<(String, String)>,
}

impl Request {
    /// Creates a request without headers.
    pub fn new(method: &str, path: &str) -> Self {
        Self {
            method: method.to_string(),
            path: path.to_string(),
            headers: Vec::new(),
        }
    }

    /// Adds a header and returns the request, so calls can be chained.
    pub fn with_header(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.to_string(), value.to_string()));
        self
    }

    /// Returns the value of the first header called `name`.
    /// Header names are compared case-insensitively; values are not.
    pub fn header(&self, name: &str) -> Option<&str> {
        todo!("look up the {name:?} header")
    }
}

/// A minimal HTTP response.
#[derive(Debug, Clone, PartialEq)]
pub struct Response {
    pub status: u16,
    pub body: String,
}

impl Response {
    /// 200 OK with a body.
    pub fn ok(body: &str) -> Self {
        Self {
            status: 200,
            body: body.to_string(),
        }
    }

    /// 401 Unauthorized with an empty body.
    pub fn unauthorized() -> Self {
        Self {
            status: 401,
            body: String::new(),
        }
    }

    /// 404 Not Found.
    pub fn not_found() -> Self {
        Self {
            status: 404,
            body: "Not Found".to_string(),
        }
    }
}

/// Anything that turns a request into a response. `Send + Sync` so a server
/// can share its handlers between threads.
pub type Handler = Box<dyn Fn(&Request) -> Response + Send + Sync>;

/// Wraps `next` so it only runs for requests that carry `X-Auth-Token: secret`.
/// Every other request gets 401 Unauthorized.
pub fn auth_middleware(_next: Handler) -> Handler {
    todo!("check the {AUTH_HEADER} header before calling the next handler")
}

/// Wraps `next` and appends `"<METHOD> <path> <status>"` to `log` for every request.
pub fn logging_middleware(_next: Handler, log: Arc<Mutex<Vec<String>>>) -> Handler {
    todo!("record each request in {log:?}")
}

/// Dispatches requests to handlers by exact path.
#[derive(Default)]
pub struct Router {
    routes: HashMap<String, Handler>,
}

impl Router {
    /// Creates a router without routes.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers `handler` for requests whose path is exactly `path`.
    pub fn route(self, path: &str, _handler: Handler) -> Self {
        todo!(
            "register a handler for {path} on a router with {} routes",
            self.routes.len()
        )
    }

    /// Calls the handler registered for the request's path, or returns 404.
    pub fn handle(&self, request: &Request) -> Response {
        todo!("dispatch {} {}", request.method, request.path)
    }
}

/// Builds the server: `/hello` answers "Hello!" to anyone, and `/secure`
/// answers "You are authorized!" behind `auth_middleware`.
pub fn setup_server() -> Router {
    todo!("route /hello and /secure")
}
