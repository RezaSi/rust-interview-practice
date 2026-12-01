# Hints for Authentication

## Hint 1: Passwords
`bcrypt::hash(password, cost)` returns the hash as a string, with the cost and a fresh random salt built into it, and `bcrypt::verify(password, &hash)` checks a password against it. Store the hash next to each user, in an account type of your own, and keep it out of the `User` you send back.

## Hint 2: Issuing Tokens
```rust
let key = EncodingKey::from_secret(secret.as_bytes())?;
let token = jsonwebtoken::encode(&Header::new(Algorithm::HS256), &claims, &key)?;
```
Create the keys once, in `app()`, and keep them in the router state. `SystemTime::now().duration_since(UNIX_EPOCH)` gives the current time for `iat` and `exp`.

## Hint 3: An Extractor for the Current User
Implement `FromRequestParts<AppState>` for a `CurrentUser(User)` type. In it, read the `Authorization` header, strip the `"Bearer "` prefix, decode the token with `jsonwebtoken::decode::<Claims>(token, &decoding_key, &Validation::new(Algorithm::HS256))`, which checks the signature and the expiry, then look the user up in the store by `sub`. Any failure is a `401`. A handler that takes `CurrentUser` as an argument then only runs for authenticated requests.

## Hint 4: An Extractor for Admins
An `Admin(User)` extractor can call `CurrentUser::from_request_parts` and then check the role. Because `CurrentUser` loaded the user from the store, that's their current role, not the one in the token, which is what makes a demotion take effect at once.

## Hint 5: Don't Give Away Which Usernames Exist
Return the same error for an unknown username and a wrong password. Answering faster for unknown usernames gives them away too, since bcrypt is slow on purpose: verify the password against a fixed dummy hash when the user doesn't exist, so both paths do the same work.

## Hint 6: The 401 Response
Put the `WWW-Authenticate: Bearer` header on every `401` in one place, the `IntoResponse` impl of your error type, rather than in each handler. Login failures are `401`s too.
