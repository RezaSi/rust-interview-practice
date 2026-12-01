# Hints for Middleware

## Hint 1: Middleware Is an Async Function
`axum::middleware::from_fn(f)` turns `async fn f(request: Request, next: Next) -> Response` into a layer. Inside, you can look at or change the request, decide not to call `next.run(request).await` at all, and change the response it returns. `from_fn_with_state(state, f)` does the same for a function that also takes `State(...)` as its first argument.

## Hint 2: The Last Layer Added Is the Outermost
`router.layer(a).layer(b)` wraps `a` in `b`: a request meets `b` first, and `b` sees whatever `a` answered, rejections included. So the request-ID layer goes last, so it puts its header on every response, the `429`s and `401`s too. The limiter goes before the key checks, so it counts rejected keys.

## Hint 3: Protecting Some Routes
`.route_layer(layer)` on a method router wraps only that route, and only when it matched: `get(list).merge(post(create).route_layer(from_fn(require_key)))` keeps `GET` public and protects `POST`. An extractor that reads the key and rejects with `401` works too, as an argument of the handlers that need it.

## Hint 4: Remembering Each Client
A `HashMap<String, Window>` behind a `Mutex`, where a window is the `Instant` it started and how many requests it has used. On each request, start a new window if the old one is at least a minute old, then allow the request if fewer than 100 have been used. `Retry-After` is the minute minus the time since the window started, in whole seconds.

## Hint 5: CORS Is a Layer You Configure
`tower_http::cors::CorsLayer::new()` with `.allow_origin([...])`, `.allow_methods([...])`, `.allow_headers([...])` and `.expose_headers([...])` handles preflight requests and adds the headers to normal ones. Origins and header names are `HeaderValue`s and `HeaderName`s; `HeaderName::from_static("x-api-key")` makes a constant one.

## Hint 6: A JSON 404 for Everything Else
`Router::fallback(handler)` handles every request that matched no route. Give it a handler that returns the JSON error.
