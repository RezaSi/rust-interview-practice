[View the Scoreboard](SCOREBOARD.md)

# Challenge 15: OAuth2 Authentication System

## Problem Statement

Implement the core of an OAuth2 authorization server: the logic behind the `/authorize` and `/token` endpoints, token introspection and revocation. Third-party applications use it to get access to a user's account without ever seeing the user's password.

The flow, from the client application's point of view:

1. Send the user to `/authorize` with the client id, a redirect URI, the scopes it wants, a random `state`, and a PKCE *code challenge*.
2. After the user approves, the server redirects back with a short-lived, single-use **authorization code**.
3. Exchange the code at `/token`, authenticating with the client secret and proving with the PKCE *code verifier* that it's the same client that started the flow. The server answers with an **access token** and a **refresh token**.
4. Call APIs with the access token. When it expires, exchange the refresh token for a new pair.

HTTP is left out: each endpoint is a method, and time is passed in as `now` (seconds since the epoch), so expiry can be tested without waiting. Codes and tokens come from a `TokenGenerator`; the tests use the provided `SequentialTokens`.

This challenge uses the `sha2` and `base64` crates for PKCE.

## Types and Function Signatures

```rust
pub const CODE_LIFETIME: u64 = 600;                     // 10 minutes
pub const ACCESS_TOKEN_LIFETIME: u64 = 3_600;           // 1 hour
pub const REFRESH_TOKEN_LIFETIME: u64 = 30 * 24 * 3_600; // 30 days

pub trait TokenGenerator: fmt::Debug { fn generate(&mut self) -> String; }

pub struct Client { pub id: String, pub secret: String, pub redirect_uris: Vec<String>, pub scopes: Vec<String> }
pub struct AuthorizeRequest { pub response_type, pub client_id, pub redirect_uri, pub scopes: Vec<String>, pub state, pub code_challenge, pub code_challenge_method }
pub struct AuthorizationGrant { pub code: String, pub state: String }
pub struct TokenRequest { pub client_id, pub client_secret, pub code, pub redirect_uri, pub code_verifier }
pub struct TokenResponse { pub access_token: String, pub refresh_token: String, pub expires_in: u64, pub scopes: Vec<String> }
pub struct TokenInfo { pub client_id: String, pub user_id: String, pub scopes: Vec<String>, pub expires_at: u64 }

pub enum OAuthError {
    InvalidRequest(String), InvalidClient, InvalidGrant(String), UnsupportedResponseType(String),
    InvalidScope(String), InvalidToken, ClientAlreadyExists(String),
}
impl OAuthError { pub fn code(&self) -> &'static str }

pub fn s256_challenge(verifier: &str) -> String
pub fn verify_pkce(verifier: &str, challenge: &str, method: &str) -> bool

impl OAuthServer {
    pub fn new(tokens: impl TokenGenerator + 'static) -> Self
    pub fn register_client(&mut self, client: Client) -> Result<(), OAuthError>
    pub fn authorize(&mut self, request: &AuthorizeRequest, user_id: &str, now: u64) -> Result<AuthorizationGrant, OAuthError>
    pub fn exchange_code(&mut self, request: &TokenRequest, now: u64) -> Result<TokenResponse, OAuthError>
    pub fn refresh(&mut self, client_id: &str, client_secret: &str, refresh_token: &str, now: u64) -> Result<TokenResponse, OAuthError>
    pub fn validate(&self, access_token: &str, now: u64) -> Result<TokenInfo, OAuthError>
    pub fn revoke(&mut self, token: &str)
}
```

All string fields are `String`. Add whatever private fields `OAuthServer` needs.

## Requirements

**PKCE**

1. `s256_challenge` is BASE64URL(SHA-256(verifier)) without `=` padding. The example from RFC 7636: verifier `dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk` gives `E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM`.
2. `verify_pkce` supports the methods `S256` and `plain` (verifier equals challenge). Any other method, including `s256`, fails.

**Clients and authorization**

3. `register_client` fails with `ClientAlreadyExists(id)` for an id that's taken.
4. `authorize` checks, in this order: the client exists (`InvalidClient`); the redirect URI is exactly one of the client's (`InvalidRequest`); `response_type` is `"code"` (`UnsupportedResponseType`); every requested scope is one of the client's (`InvalidScope` with the first bad scope), where an empty list means all of the client's scopes; a PKCE challenge is present with method `S256` or `plain` (`InvalidRequest`).
5. On success it issues a code, valid for `CODE_LIFETIME` seconds, and returns it with the request's `state`.

**Token endpoint**

6. `exchange_code` first authenticates the client: unknown id or wrong secret is `InvalidClient`.
7. Then the code must exist, not be used yet, not be expired (a code issued at `t` works until `t + CODE_LIFETIME - 1`), belong to this client, have been issued for the same redirect URI, and pass PKCE. Any failure is `InvalidGrant`, and a failed attempt doesn't use up the code.
8. A successful exchange returns new access and refresh tokens with `expires_in = ACCESS_TOKEN_LIFETIME` and the granted scopes. The code can't be used again: a second attempt is `InvalidGrant` **and revokes every token issued from that code**, since a reused code suggests someone stole it.

**Refresh**

9. `refresh` authenticates the client (`InvalidClient`), then needs a refresh token that exists, isn't revoked or expired, and belongs to this client; otherwise `InvalidGrant`.
10. Refresh tokens rotate: a successful refresh returns a new access token *and* a new refresh token, and the old refresh token can't be used again. Using it again is `InvalidGrant` and revokes everything issued under that grant. Older access tokens stay valid until they expire.

**Validation and revocation**

11. `validate` returns the client, user, scopes and expiry for a valid access token, and `InvalidToken` for anything else: unknown, revoked, expired (a token expiring at `e` is valid until `e - 1`), or a refresh token.
12. `revoke` with an access token invalidates just that token. With a refresh token, it invalidates the whole grant: the refresh token and every access token issued with it. Unknown tokens are ignored.

**Errors**

13. `code()` returns the RFC error codes: `invalid_request`, `invalid_client`, `invalid_grant`, `unsupported_response_type`, `invalid_scope`, `invalid_token`, and `client_already_exists` for the extra variant. (`Display` is provided and uses it.)

## Example

```rust
let mut server = OAuthServer::new(SequentialTokens::default());
server.register_client(Client {
    id: "app".into(),
    secret: "app-secret".into(),
    redirect_uris: vec!["https://app.example.com/callback".into()],
    scopes: vec!["read".into(), "write".into()],
})?;

let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
let grant = server.authorize(&AuthorizeRequest {
    response_type: "code".into(),
    client_id: "app".into(),
    redirect_uri: "https://app.example.com/callback".into(),
    scopes: vec!["read".into()],
    state: "xyz".into(),
    code_challenge: s256_challenge(verifier),
    code_challenge_method: "S256".into(),
}, "user-42", now)?;

let tokens = server.exchange_code(&TokenRequest {
    client_id: "app".into(),
    client_secret: "app-secret".into(),
    code: grant.code,
    redirect_uri: "https://app.example.com/callback".into(),
    code_verifier: verifier.into(),
}, now)?;

let info = server.validate(&tokens.access_token, now)?;   // user-42, scopes ["read"]
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 15` from the repository root. It copies the starter code to `challenge-15/submissions/<your-username>/solution.rs`.
- **Implement** everything marked with `todo!()`.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-15/submissions/<your-username>
cargo test
```

Or from the `challenge-15/` directory:

```bash
./run_tests.sh <your-username>
```
