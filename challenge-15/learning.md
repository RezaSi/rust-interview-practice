# Learning Materials for OAuth2 Authentication System

## The Authorization Code Flow

OAuth2 lets a user give an application limited access to their account without handing it their password. Four parties are involved: the **user**, the **client** (the application), the **authorization server** (what you're building) and the **resource server** (the API that accepts tokens).

```
client ──(1) redirect user to /authorize?client_id&redirect_uri&scope&state&code_challenge──▶ server
user   ──(2) logs in and approves────────────────────────────────────────────────────────────▶ server
server ──(3) redirect to redirect_uri?code&state─────────────────────────────────────────────▶ client
client ──(4) POST /token code + client secret + code_verifier────────────────────────────────▶ server
server ──(5) access_token + refresh_token────────────────────────────────────────────────────▶ client
```

The code travels through the user's browser (step 3), where it can leak through browser history, logs or a malicious app registered for the same redirect scheme. That's why it's short-lived, single-use, bound to one client and one redirect URI, and protected by PKCE.

## Why PKCE

Proof Key for Code Exchange (RFC 7636) closes the gap where an attacker intercepts the code. Before step 1 the client makes up a random secret, the *verifier*, and sends only its hash, the *challenge*. At step 4 it sends the verifier itself. An attacker who stole the code doesn't have the verifier, so the code is useless to them. OAuth 2.1 requires PKCE for every client, which is why this server refuses requests without it.

`plain` (challenge equals verifier) exists for clients that can't compute SHA-256; `S256` is what everyone should use.

## Rotation and Reuse Detection

A refresh token is long-lived, so a stolen one is dangerous. With **rotation**, every refresh returns a new refresh token and invalidates the old one. If the old one ever shows up again, either the client has a bug or two parties hold the token, and the server can't tell which is the attacker. The safe response is to revoke the whole grant and make the user log in again. The same reasoning applies to a code presented twice. Both rules come from the OAuth 2.0 Security Best Current Practice.

## Modeling: Grants and Lifecycles

Tokens come and go, but they all belong to one decision: *this user allowed this client these scopes*. Making that a record (a grant) that tokens point to keeps the rules simple:

```rust
struct Grant { client_id: String, user_id: String, scopes: Vec<String>, revoked: bool }
struct AccessToken { grant: u64, expires_at: u64 }
struct RefreshToken { grant: u64, expires_at: u64, used: bool }
```

Revoking a grant is one assignment; checking a token is "does it exist, is its grant still valid, has it expired". Each kind of token goes through a small lifecycle (issued, then used or expired or revoked), and writing those states down explicitly, as fields or as enums, is how you avoid the bugs where a token is "sort of" valid.

## Time as an Argument

Instead of reading the clock inside the server, every method takes `now`. The server becomes a pure state machine: the same inputs always give the same outputs, and tests can jump an hour ahead by passing a bigger number. The HTTP layer calls it with the real time, for example `SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs()`. A `Clock` trait achieves the same thing when time is needed deep inside a call stack.

## Security Details That Matter in Real Code

- **Random tokens:** codes and tokens must come from a cryptographically secure random generator with at least 128 bits of entropy. The [`getrandom`](https://docs.rs/getrandom) crate gives you OS randomness; `rand::rngs::OsRng` does too. `SequentialTokens` exists only to make tests readable.
- **Constant-time comparison:** comparing a secret with `==` can leak, through timing, how many leading bytes were right. The [`subtle`](https://docs.rs/subtle) crate provides `ConstantTimeEq`.
- **Storing client secrets:** store a hash, not the secret. For high-entropy random secrets a SHA-256 hash is enough; human-chosen passwords need a slow hash like Argon2.
- **Opaque tokens vs JWTs:** the tokens here are random strings looked up in server state, so revocation is instant. JWTs can be checked without a lookup, but can't be revoked before they expire without a denylist, which is why their lifetimes are kept short.

## In Real Projects

Few teams write an authorization server; they run one (Keycloak, Ory Hydra, Auth0, Zitadel). What you'll write is the client side, and the [`oauth2`](https://docs.rs/oauth2) crate handles it, PKCE included. Knowing the server's rules is what lets you debug the client side when a token request fails with `invalid_grant`.

## Coming from Go

If you solved this challenge in the Go track:

- **Hashing and encoding:** `sha256.Sum256` plus `base64.RawURLEncoding` corresponds to `Sha256::digest` plus `URL_SAFE_NO_PAD`.
- **Constant time:** Go has `crypto/subtle.ConstantTimeCompare` in the standard library; Rust has the `subtle` crate, or the few lines in the hints.
- **Randomness:** Go's `crypto/rand` corresponds to `getrandom` or `rand::rngs::OsRng`. Rust's standard library doesn't include a random number generator.
- **Time:** the Go version calls `time.Now()` inside the handlers, so tests sleep or fake a clock. Passing `now` in removes that problem entirely.
- **Handlers:** Go's version writes JSON from `http.HandlerFunc`s. Here each endpoint returns a `Result`, and mapping `OAuthError::code()` to a JSON error body and status code is one function in whichever web framework you use.

## Further Reading

- [RFC 6749: The OAuth 2.0 Authorization Framework](https://www.rfc-editor.org/rfc/rfc6749), section 4.1 (authorization code grant) and 5.2 (error codes)
- [RFC 7636: Proof Key for Code Exchange](https://www.rfc-editor.org/rfc/rfc7636)
- [RFC 9700: OAuth 2.0 Security Best Current Practice](https://www.rfc-editor.org/rfc/rfc9700)
- [The `oauth2` crate](https://docs.rs/oauth2), for the client side
