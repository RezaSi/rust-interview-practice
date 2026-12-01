# Learning Materials for Authentication

## Storing Passwords

Passwords are stored as slow, salted hashes, never as text and never with a fast hash like SHA-256. If the database leaks, a fast hash lets an attacker try billions of guesses per second; bcrypt, scrypt and Argon2 are designed to make each guess expensive, and the salt makes every hash different even for the same password, so one guess can't be checked against everyone at once.

```rust
let hash = bcrypt::hash("Str0ng!Pass", 12)?;     // "$2b$12$..." with cost and salt inside
assert!(bcrypt::verify("Str0ng!Pass", &hash)?);
```

The cost is a power of two: each step up doubles the time. OWASP's Password Storage Cheat Sheet recommends a bcrypt cost of at least 10, or Argon2id for new systems; the argon2 crate implements it. Tests use the minimum, 4, because a test suite that registers dozens of users can't wait a quarter of a second for each.

bcrypt only reads the first 72 bytes of a password and ignores the rest, so two long passwords that share their first 72 bytes are the same password to it. Rejecting longer passwords, as this challenge does, makes that limit visible instead of surprising.

## JSON Web Tokens

A JWT is three base64url parts separated by dots: a header saying how it's signed, the claims, and a signature over both. Anyone can read the claims; only someone with the key can make a valid signature. The server doesn't store tokens, which is the point: any server with the key can verify one.

```rust
#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String, // who
    exp: u64,    // until when
}

let token = encode(&Header::new(Algorithm::HS256), &claims, &EncodingKey::from_secret(secret)?)?;
let data = decode::<Claims>(&token, &DecodingKey::from_secret(secret)?, &Validation::new(Algorithm::HS256))?;
```

What `decode` checks matters more than how a token is made:

- **The algorithm is fixed by the server.** `Validation::new(Algorithm::HS256)` accepts HS256 only. A server that trusts the token's own `alg` header can be tricked into accepting unsigned tokens or treating a public key as an HMAC secret; RFC 8725 lists these attacks.
- **`exp` is required and checked**, with 60 seconds of leeway by default for clocks that disagree a little.
- **The signature is checked** against your secret. HS256 secrets need to be long and random; a short guessable one can be brute-forced from any token.

## Tokens Are Snapshots

Claims are true when the token is issued, and the server can't take them back. A role in the claims stays in the token after an admin demotes the user, until it expires. Two ways to deal with that:

- **Short-lived tokens** with refresh, so stale claims don't live long.
- **Checking the store** for anything that can change, using the token only to know who the user is. That costs a lookup per request, which a database or cache handles easily, and makes changes take effect at once. This challenge does that.

Deleting a user is the same problem: a token for a deleted account should stop working, which a store lookup also gives you.

## Authentication as an Extractor

In axum, the natural home for "who is this?" is an extractor:

```rust
struct CurrentUser(User);

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let token = bearer_token(&parts.headers).ok_or(ApiError::Unauthenticated)?;
        let user = state.verify(token).ok_or(ApiError::Unauthenticated)?;
        Ok(CurrentUser(user))
    }
}

async fn profile(CurrentUser(user): CurrentUser) -> Json<User> {
    Json(user)
}
```

The handler can't run without a verified user, and it can't forget to check: the check is in its signature. Authorization layers on top the same way, with an `Admin` extractor built from `CurrentUser`, or a check in the handler when the rule depends on the data, like "only the author may edit this post".

## Not Leaking Information

- **Same answer for every failed login.** "No such user" and "wrong password" tell an attacker which usernames are worth guessing passwords for.
- **Same time, too.** Skipping bcrypt for unknown usernames makes them answer much faster, which reveals the same thing. Verifying against a dummy hash keeps the work equal.
- **`401` versus `403`.** `401 Unauthorized` means "I don't know who you are": no credentials, or bad ones. It comes with a `WWW-Authenticate` header naming the scheme to use, `Bearer` for tokens (RFC 6750). `403 Forbidden` means "I know who you are, and you may not do this."
- **Nothing secret in responses.** Not the password, not the hash, not why a token was rejected in detail.

## Coming from Go

- **Hashing.** `golang.org/x/crypto/bcrypt` has `GenerateFromPassword` and `CompareHashAndPassword`, the same algorithm and the same 72-byte limit; recent versions return an error for longer passwords instead of ignoring the rest.
- **JWTs.** `github.com/golang-jwt/jwt` plays the part of the jsonwebtoken crate. Its parse function takes a key function that receives the token, and checking `token.Method` inside it is how Go code pins the algorithm; `Validation::new(Algorithm::HS256)` does that in one place.
- **Middleware versus extractors.** A Gin auth middleware puts the user in the context with `c.Set("user", user)`, and each handler takes it out with `c.Get`, as an untyped value that might be missing. An axum extractor makes the verified user a typed argument, so a handler that needs one can't run without it.
- **Claims as a snapshot.** Nothing about this changes between languages: a Go service that reads the role from the token has the same demotion problem.

## Further Reading

- [OWASP Password Storage Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html) and [Authentication Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Authentication_Cheat_Sheet.html)
- [RFC 8725: JSON Web Token Best Current Practices](https://www.rfc-editor.org/rfc/rfc8725), and [RFC 6750](https://www.rfc-editor.org/rfc/rfc6750) on bearer tokens
- [jsonwebtoken](https://docs.rs/jsonwebtoken/latest/jsonwebtoken/), [bcrypt](https://docs.rs/bcrypt/latest/bcrypt/) and [argon2](https://docs.rs/argon2/latest/argon2/)
- axum's [jwt example](https://github.com/tokio-rs/axum/tree/main/examples/jwt)
