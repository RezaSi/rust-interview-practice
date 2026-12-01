# Learning Materials for Middleware

## Layers and Services

axum is built on tower. A tower `Service` takes a request and returns a future of a response; a `Layer` wraps a service in another service. A router is a service, and middleware is a layer around it:

```rust
let app = Router::new()
    .route("/", get(handler))
    .layer(TimeoutLayer::new(Duration::from_secs(10)))
    .layer(CompressionLayer::new());
```

Because they share the `Service` trait, layers from tower, tower-http and other crates all work with axum, and they compose.

## Writing Middleware With `from_fn`

The easiest way to write your own is an async function:

```rust
async fn timing(request: Request, next: Next) -> Response {
    let started = Instant::now();
    let path = request.uri().path().to_owned();
    let response = next.run(request).await;
    tracing::info!(%path, status = %response.status(), elapsed = ?started.elapsed());
    response
}

let app = Router::new().route("/", get(handler)).layer(middleware::from_fn(timing));
```

Everything before `next.run` happens on the way in, everything after on the way out. Returning early without calling `next` short-circuits the request: that's how authentication middleware rejects. `from_fn_with_state` gives the function access to the router's state, and the function can also take extractors, such as `HeaderMap`, before the request.

## Order

Each `.layer` call wraps everything added before it, so the last one is the outermost:

```rust
Router::new()
    .route("/", get(handler))
    .layer(a) // inner
    .layer(b) // outer: sees the request first and the response last
```

That ordering decides behavior. A layer only adds headers to responses produced inside it: a request-ID layer inside the rate limiter never sees the limiter's `429`s. A layer only counts requests that reach it: a limiter inside the authentication check never sees requests with bad keys. When something works for most responses but not all, check the order first. `tower::ServiceBuilder` reads the other way around, top to bottom from the outside in, if you find that easier to follow.

## Passing Data to Handlers

Middleware can hand information to the handlers behind it through the request's extensions, a map from type to value:

```rust
#[derive(Clone)]
struct CurrentUser {
    id: u64,
}

async fn authenticate(mut request: Request, next: Next) -> Result<Response, StatusCode> {
    let user = user_from_token(request.headers()).ok_or(StatusCode::UNAUTHORIZED)?;
    request.extensions_mut().insert(CurrentUser { id: user });
    Ok(next.run(request).await)
}

async fn profile(Extension(user): Extension<CurrentUser>) -> String {
    format!("user {}", user.id)
}
```

If the extension is missing, because the middleware wasn't applied to that route, `Extension` rejects the request with a `500`. A custom extractor that implements `FromRequestParts` is the other common way to do authentication: the handler asks for a `CurrentUser` argument, and the extractor reads the header and rejects on its own. Extractors fit checks that only some handlers need; middleware fits things that apply to whole groups of routes.

## Applying Middleware to Some Routes

- `Router::layer` wraps every route, and the fallback too.
- `Router::route_layer` wraps the routes added so far, and only runs when a route matched, so unknown paths still get a `404` rather than a `401`.
- `MethodRouter::route_layer` wraps a single method of a single path.
- `Router::merge` and `Router::nest` combine separately built routers, each with its own layers.

## Rate Limiting

A fixed window is the simplest scheme: count requests per client, and reset the count when the window ends. It allows a burst of up to twice the limit around a window boundary, which sliding windows and token buckets smooth out; classic challenge 29 implements those. Whatever the algorithm, give the limiter a clock it doesn't own. `tokio::time::Instant` follows Tokio's clock, which tests can pause and move with `tokio::time::advance`.

Who counts as a client is a security decision. The address that connected is the reverse proxy's when the service runs behind one, so the real client comes from a header the proxy sets, such as `X-Forwarded-For`. That header is only trustworthy if the proxy overwrites it; a service exposed directly would be trusting whatever the client sends. The connection's own address is available in axum through `ConnectInfo`.

`429 Too Many Requests` comes from RFC 6585, along with the advice to send `Retry-After`.

## CORS

Browsers don't let a page on one origin read responses from another unless the server agrees, through CORS headers. For requests that aren't "simple", such as a `POST` with a JSON body or a custom header like `X-API-Key`, the browser first sends a preflight `OPTIONS` request asking what's allowed, and only sends the real request if the answer allows it.

`CorsLayer` from tower-http answers preflights and adds `Access-Control-Allow-Origin` to responses for allowed origins. Two details trip people up:

- **Exposed headers.** Scripts can only read a few response headers unless the server lists the others in `Access-Control-Expose-Headers`. A page that wants to show the request ID or the rate-limit headers needs them exposed.
- **Order.** A preflight carries no API key, so CORS has to answer it before the authentication check sees it. Putting the CORS layer outside authentication does that.

CORS is enforced by browsers. It doesn't stop `curl` or another server from calling the API; that's what authentication is for.

## Coming from Go

- **Middleware.** A Gin middleware is a `func(c *gin.Context)` that calls `c.Next()` and can stop the chain with `c.Abort()`. An axum `from_fn` middleware calls `next.run(request).await`, and stops the chain by returning a response without calling it. Gin middleware sets values with `c.Set("user", u)` and handlers read them with `c.Get`, untyped; axum's extensions are keyed by type, so `Extension<CurrentUser>` gets exactly a `CurrentUser`.
- **Order.** `router.Use(a, b)` in Gin runs `a` before `b`, top to bottom. `.layer(a).layer(b)` in axum runs `b` first. Same idea, opposite reading direction; `ServiceBuilder` reads like Gin.
- **Groups.** `router.Group("/admin", requireAdmin)` maps to a separate `Router` with its own `route_layer`, merged or nested into the main one.
- **Libraries.** Gin has `gin-contrib/cors` and friends; the tower-http crate has CORS, compression, timeouts, request IDs, tracing and more, and they work with any tower-based framework, not only axum.

## Further Reading

- [Middleware](https://docs.rs/axum/latest/axum/middleware/index.html), in axum's documentation, especially [ordering](https://docs.rs/axum/latest/axum/middleware/index.html#ordering) and [passing state from middleware to handlers](https://docs.rs/axum/latest/axum/middleware/index.html#passing-state-from-middleware-to-handlers)
- [tower-http](https://docs.rs/tower-http/latest/tower_http/), and its [`CorsLayer`](https://docs.rs/tower-http/latest/tower_http/cors/struct.CorsLayer.html)
- [Cross-Origin Resource Sharing](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS), on MDN
- [RFC 6585, section 4: 429 Too Many Requests](https://www.rfc-editor.org/rfc/rfc6585#section-4)
