[View the Scoreboard](SCOREBOARD.md)

# Axum Challenge 1: Basic Routing

Build a small **user management API** with axum: routes for each HTTP method, path and query parameters, JSON request bodies, and an in-memory store shared by every handler. The tests call your router directly, the same way axum's own examples test theirs, so there's no server to start.

## Challenge Requirements

`app()` returns the API's router. Every call creates a store of its own, holding three sample users:

| id | name | email | age |
|----|------|-------|-----|
| 1 | John Doe | john@example.com | 30 |
| 2 | Jane Smith | jane@example.com | 25 |
| 3 | Bob Wilson | bob@example.com | 35 |

The routes:

- `GET /users` lists every user, in id order.
- `GET /users/{id}` returns one user.
- `POST /users` creates a user from a JSON body with `name`, `email` and `age`, answering `201 Created`. New users get the next id, starting at 4; ids are never reused, even after a delete.
- `PUT /users/{id}` replaces a user's `name`, `email` and `age` with the ones in the body.
- `DELETE /users/{id}` deletes a user and says so in `message`.
- `GET /users/search?name=...` lists the users whose name contains the text, ignoring case.

Every response, errors included, is JSON in the `ApiResponse` shape: `success`, then `data` on success or `error` on failure, with fields that don't apply left out. The errors:

- `400 Bad Request` for an id that isn't a non-negative integer, a body that isn't a valid user (broken JSON, missing fields, wrong types), and a search without a `name`.
- `400 Bad Request` also for a user that fails validation: the name can't be blank, the email has to contain `@`, and the age can be at most 150.
- `404 Not Found` for a user that doesn't exist.

A request that fails changes nothing.

## Types and Function Signatures

```rust
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub age: u32,
}

pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,      // left out when None
    pub message: Option<String>,
    pub error: Option<String>,
}

pub fn app() -> Router;
```

## Request and Response Examples

**GET /users/2**

```json
{
  "success": true,
  "data": {"id": 2, "name": "Jane Smith", "email": "jane@example.com", "age": 25}
}
```

**POST /users** with the body

```json
{"name": "Alice Johnson", "email": "alice@example.com", "age": 28}
```

answers `201 Created`:

```json
{
  "success": true,
  "data": {"id": 4, "name": "Alice Johnson", "email": "alice@example.com", "age": 28}
}
```

**GET /users/99**

```json
{"success": false, "error": "user not found"}
```

**DELETE /users/3**

```json
{"success": true, "message": "user deleted"}
```

The wording of `error` and `message` is up to you; the tests check that they're there.

## Testing Requirements

Your solution must pass tests for:

- listing the sample users, and getting one by id
- `404` for a user that doesn't exist and `400` for an id that isn't a number
- creating a user, with ids that keep counting up after deletes
- `400` for a body that isn't valid JSON for a user, and for a user that fails validation
- updating a user, `404` when it doesn't exist, and `400` without changing anything when the update is invalid
- deleting a user, and `404` when deleting it again
- searching names without regard to case, and `400` without a name
- every `app()` having a store of its own
- every response being JSON in the `ApiResponse` shape, errors included

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh crates/axum/challenge-1-basic-routing` from the repository root. It copies the starter code to `crates/axum/challenge-1-basic-routing/submissions/<your-username>/solution.rs`.
- **Implement** `app()` and its handlers.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd crates/axum/challenge-1-basic-routing/submissions/<your-username>
cargo test
```

Or from the challenge's directory:

```bash
./run_tests.sh <your-username>
```

The first build compiles axum and its dependencies, which takes a minute or two. Later runs only recompile your code.
