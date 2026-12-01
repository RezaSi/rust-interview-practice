[View the Scoreboard](SCOREBOARD.md)

# Axum Challenge 2: Middleware

Build an **articles API** and the middleware a production service puts around it: request IDs for tracing, API keys for the routes that change data, rate limiting per client, and CORS for browsers. Middleware in axum is tower layers, and most of the difficulty is in what wraps what: which requests a layer sees, and which responses get its headers.

## Challenge Requirements

`app()` returns the router, with a fresh store holding two articles:

| id | title | author |
|----|-------|--------|
| 1 | Getting Started with Axum | Alice |
| 2 | Middleware in Depth | Bob |

**Routes.** Responses use the `ApiResponse` shape from challenge 1.

- `GET /articles` and `GET /articles/{id}` are public.
- `POST /articles` (answering `201`) and `PUT /articles/{id}` need either API key. Both take a JSON body with `title`, `content` and `author`, none of them blank.
- `DELETE /articles/{id}` and `GET /admin/stats` need the admin key. The stats are `{"articles": <how many there are>}`.
- Any other path is a `404` in the same JSON error shape.

**API keys** come in the `X-API-Key` header. `ADMIN_KEY` may do everything and `USER_KEY` may create and update. A missing or unknown key on a protected route is `401 Unauthorized`; the user key on an admin route is `403 Forbidden`.

**Request IDs.** Every response, whatever its status, has an `X-Request-ID` header. If the request brought a well-formed one, 1 to 64 ASCII letters, digits, dashes or underscores, it's sent back unchanged; otherwise the server makes up a new one, different for every request.

**Rate limiting.** Each client may make `RATE_LIMIT` (100) requests per minute. The client is the first address in the `X-Forwarded-For` header, or one shared "unknown" client when there's no header. A client's first request starts a one-minute window; when it ends, the next request starts a new one.

- Every response has `X-RateLimit-Limit: 100` and `X-RateLimit-Remaining`, the requests left in the window after this one.
- A request over the limit gets `429 Too Many Requests` in the JSON error shape, with a `Retry-After` header giving the seconds until the window ends.
- The limit counts every request, including the ones rejected for a bad API key, so that keys can't be guessed at full speed.
- Use `tokio::time::Instant` for the limiter's clock, so that tests can move time forward.

**CORS.** Browsers on `http://localhost:3000` and `https://example.com` may call the API with `GET`, `POST`, `PUT` and `DELETE`, sending `Content-Type`, `X-API-Key` and `X-Request-ID`, and may read the `X-Request-ID` and rate-limit headers of responses. Preflight requests are answered without an API key. Other origins get no CORS headers.

## Types and Function Signatures

```rust
pub const ADMIN_KEY: &str = "admin-key-123";
pub const USER_KEY: &str = "user-key-456";
pub const RATE_LIMIT: u32 = 100;

pub struct Article {
    pub id: u64,
    pub title: String,
    pub content: String,
    pub author: String,
}

pub struct ApiResponse<T> { /* as in challenge 1 */ }

pub fn app() -> Router;
```

## Request and Response Examples

**POST /articles** without a key:

```text
HTTP/1.1 401 Unauthorized
x-request-id: req-7
x-ratelimit-limit: 100
x-ratelimit-remaining: 93
content-type: application/json

{"success": false, "error": "a valid X-API-Key header is required"}
```

The 101st request in a minute:

```text
HTTP/1.1 429 Too Many Requests
x-request-id: req-101
retry-after: 42
x-ratelimit-limit: 100
x-ratelimit-remaining: 0

{"success": false, "error": "rate limit exceeded"}
```

## Testing Requirements

Your solution must pass tests for:

- reading articles without a key, and JSON `404`s for missing articles and unknown routes
- `401` without a valid key, `403` for the user key on admin routes, and both keys creating and updating
- an `X-Request-ID` on every response, unique when generated, kept when well-formed, replaced when not
- rate-limit headers counting down, `429` with `Retry-After` over the limit, the window resetting after a minute, separate limits per client, and rejected requests counting too
- preflight requests answered for the allowed origins, with the allowed methods and headers, and no CORS headers for other origins

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh crates/axum/challenge-2-middleware` from the repository root. It copies the starter code to `crates/axum/challenge-2-middleware/submissions/<your-username>/solution.rs`.
- **Implement** `app()`, its handlers and its middleware.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd crates/axum/challenge-2-middleware/submissions/<your-username>
cargo test
```

Or from the challenge's directory:

```bash
./run_tests.sh <your-username>
```

The first build compiles axum and its dependencies, which takes a minute or two. Later runs only recompile your code.
