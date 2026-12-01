[View the Scoreboard](SCOREBOARD.md)

# Axum Challenge 4: Authentication

Build the **authentication part of an API**: registration with password rules, passwords stored as bcrypt hashes, login that hands out JSON Web Tokens, routes that need a token, and admin routes that need the admin role. Most of the tests are about what must not work: forged tokens, expired tokens, logins that leak which usernames exist, and a demoted admin whose old token still gets in.

## Challenge Requirements

`app(config)` returns the router, with a store that starts with one account: user 1, username `admin`, email `admin@example.com`, role `admin`, and the password from `config.admin_password`.

**Passwords** are never stored or returned. `hash_password` hashes with bcrypt at the given cost, and `verify_password` checks a password against such a hash. Use them for every account, with `config.bcrypt_cost` as the cost.

**Routes.** Responses use the `ApiResponse` shape.

- `GET /health` is public and answers `200`.
- `POST /auth/register` takes `username`, `email` and `password` and answers `201` with the new user, whose role is `user`. Ids continue from 2.
  - Usernames are 3 to 20 ASCII letters, digits or underscores.
  - Emails have something before the `@` and a domain after it that contains a dot and doesn't start or end with one, with no whitespace.
  - Passwords have at least 8 characters and at most 72 bytes, which is all bcrypt reads, with at least one uppercase letter, one lowercase letter, one digit and one character that's neither a letter nor a digit.
  - Usernames and emails are unique, ignoring ASCII case: `Ada` is taken if `ada` is. A taken one is `409 Conflict`.
- `POST /auth/login` takes `username` (matched ignoring case) and `password`, and answers `200` with `{"token": ..., "user": ...}`. A wrong password and a username that doesn't exist get exactly the same `401` response.
- `GET /profile` returns the current user; `PUT /profile` takes `{"email": ...}` and changes their email, with the same rules and uniqueness as registration.
- `POST /auth/refresh` returns `{"token": ...}`, a new token for the current user.
- `GET /admin/users` lists every user, in id order. Admins only.
- `PUT /admin/users/{id}/role` takes `{"role": "user"}` or `{"role": "admin"}` and returns the changed user. Admins only. An admin can't change their own role (`400`), so the last admin can't lock everyone out; a user that doesn't exist is `404`.

**Tokens** are JWTs signed with HS256 and `config.jwt_secret`, carrying the `Claims` from the starter code: `sub` is the user's id as a string, `role` their role at the time, `iat` when the token was issued and `exp` when it expires, `config.token_lifetime` later, both in seconds since the Unix epoch. Clients send them as `Authorization: Bearer <token>`.

A route that needs a token answers `401` with a `WWW-Authenticate: Bearer` header when there's no usable token: no header, another scheme, a token that doesn't verify with the secret, an expired token, or a token for a user that doesn't exist. Admin routes answer `403` to a valid token of a user who isn't an admin.

**Roles are checked against the store, not the token.** A token says who the user is; what they may do depends on their role now. A user promoted to admin can use admin routes with the token they already have, and an admin who is demoted loses access at once, even with a token issued while they were an admin.

## Types and Function Signatures

```rust
pub struct AuthConfig {
    pub jwt_secret: String,
    pub bcrypt_cost: u32,
    pub token_lifetime: Duration,
    pub admin_password: String,
}

pub struct User {
    pub id: u64,
    pub username: String,
    pub email: String,
    pub role: Role,
}

pub enum Role { User, Admin }

pub struct Claims {
    pub sub: String,
    pub role: Role,
    pub iat: u64,
    pub exp: u64,
}

pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

pub fn hash_password(password: &str, cost: u32) -> String;
pub fn verify_password(password: &str, hash: &str) -> bool;
pub fn app(config: AuthConfig) -> Router;
```

## Request and Response Examples

**POST /auth/login** with `{"username": "ada", "password": "Str0ng!Pass"}`:

```json
{
  "success": true,
  "data": {
    "token": "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIyIiwicm9sZSI6InVzZXIiLC...",
    "user": {"id": 2, "username": "ada", "email": "ada@example.com", "role": "user"}
  }
}
```

**GET /profile** without a token:

```text
HTTP/1.1 401 Unauthorized
www-authenticate: Bearer
content-type: application/json

{"success": false, "error": "a valid bearer token is required"}
```

## Testing Requirements

Your solution must pass tests for:

- bcrypt hashes that verify, don't contain the password, and differ for the same password
- registering users, with every username, email and password rule, and unique usernames and emails ignoring case
- logging in with a signed token whose claims match the rules above, including the built-in admin
- the same `401` for a wrong password and an unknown username
- `401` with `WWW-Authenticate: Bearer` for missing and malformed headers, tokens signed with another secret, expired tokens and tokens for users that don't exist
- the profile, changing the email, and refreshing the token
- listing users and changing roles as an admin, `403` for everyone else, and role changes that take effect at once
- rejecting unknown roles, missing users, and admins changing their own role

The tests use a bcrypt cost of 4, the lowest bcrypt allows, so that hashing takes milliseconds; production code uses 12 or so.

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh crates/axum/challenge-4-authentication` from the repository root. It copies the starter code to `crates/axum/challenge-4-authentication/submissions/<your-username>/solution.rs`.
- **Implement** the two password functions, `app()` and its handlers.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd crates/axum/challenge-4-authentication/submissions/<your-username>
cargo test
```

Or from the challenge's directory:

```bash
./run_tests.sh <your-username>
```

The first build compiles axum, jsonwebtoken and bcrypt, which takes a minute or two. Later runs only recompile your code. This challenge needs Rust 1.88 or newer.
