# Hints for OAuth2 Authentication System

## Hint 1: PKCE in One Line
`sha2::Sha256::digest(bytes)` hashes in one call (the method comes from the `sha2::Digest` trait, so import it). With the `base64::Engine` trait in scope, `base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(hash)` produces the URL-safe, unpadded encoding PKCE needs.

## Hint 2: Model Grants, Not Just Tokens
Several rules say "revoke everything issued under ...": a reused code, a reused refresh token, a revoked refresh token. That's easy if every access token and refresh token points to a *grant*: one record holding the client, the user, the scopes and a `revoked` flag. Revoking means flipping one flag, and validation checks it.

A possible set of private maps: clients by id, pending codes by code, grants by a numeric id, access tokens by token, refresh tokens by token.

## Hint 3: Keep Used Codes Around
To detect a code being used twice, don't delete it after a successful exchange. Remember which grant it produced (`Option<u64>`). A second exchange then finds the code, sees it was used, and revokes that grant.

## Hint 4: Borrowing While Updating
`let pending = self.codes.get(code)?` borrows `self.codes`. You can't call `&mut self` methods while `pending` is alive. Copy what you need out of it (ids are `Copy`, strings can be cloned), or finish the checks first, and only then mutate.

## Hint 5: One Helper per Repeated Step
Client authentication happens in two places, and so does issuing an access and refresh token pair. Small private helpers like `fn authenticate(&self, id, secret) -> Result<(), OAuthError>` and `fn issue_tokens(&mut self, grant: u64, now: u64) -> TokenResponse` keep the endpoint methods readable.

## Hint 6: Expiry Boundaries
Store `expires_at = now + LIFETIME` and treat a token as expired when `now >= expires_at`. The tests check the exact boundary.

## Hint 7: Comparing Secrets
`==` on strings stops at the first different byte, and the time that takes can leak information. A constant-time comparison looks at every byte:

```rust
fn constant_time_eq(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |acc, (x, y)| acc | (x ^ y)) == 0
}
```
