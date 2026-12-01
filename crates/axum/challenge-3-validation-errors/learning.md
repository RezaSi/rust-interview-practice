# Learning Materials for Validation and Errors

## Parse, Don't Validate

A common way to check input is a function that looks at a struct and returns `true` or `false`. The trouble is that nothing stops code from using the struct without calling it. A better shape turns unchecked input into a different type that can only hold valid data:

```rust
struct SignupInput {              // straight from the request
    email: Option<String>,
    age: Option<i64>,
}

struct Signup {                   // only made by `validate`
    email: Email,
    age: u8,
}

fn validate(input: SignupInput) -> Result<Signup, Vec<FieldError>> { /* ... */ }
```

Everything after `validate` takes a `Signup`, and the compiler guarantees it was checked. Making `price_cents` a `u64` in the product, but an `i64` in the input, is the same idea: a negative price can be described in the input, so it can be reported, but it can't exist in a product.

## Reporting Every Problem

A form that shows one error, then the next after you fix it, is frustrating. Collect problems instead of returning at the first one:

```rust
let mut problems = Vec::new();
if input.email.as_deref().is_none_or(|email| !email.contains('@')) {
    problems.push(FieldError::new("email", "must be an email address"));
}
if input.age.is_none_or(|age| !(13..=130).contains(&age)) {
    problems.push(FieldError::new("age", "must be 13 to 130"));
}
if !problems.is_empty() {
    return Err(problems);
}
```

Name fields the way the client sent them, including positions in lists (`tags[1]`), so a client can put each message next to the right input.

## Text Length Is Not Byte Length

`str::len` counts bytes. `"é"` is one character and two bytes, `"🦀"` one character and four. A limit of 100 characters checked with `len()` rejects shorter names in other languages and accepts nothing it should reject. `chars().count()` counts Unicode scalar values, which is what most limits mean. User-perceived characters, where an emoji with a skin tone is one symbol made of several scalar values, need the unicode-segmentation crate.

## Errors That Carry Their Status

One error enum for the whole API, with `IntoResponse` deciding the status and body, keeps handlers about the happy path:

```rust
enum ApiError {
    Invalid(Vec<FieldError>),
    NotFound,
    Conflict(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            ApiError::Invalid(details) => (StatusCode::BAD_REQUEST, Json(json!({ "details": details }))).into_response(),
            ApiError::NotFound => StatusCode::NOT_FOUND.into_response(),
            ApiError::Conflict(message) => (StatusCode::CONFLICT, message).into_response(),
        }
    }
}
```

A `From` impl for errors from libraries, like a database error, lets `?` convert them too; that's usually where a `500` comes from, logged with the details and answered without them.

Which status for what is partly convention. `400` for input that can't be read is universal. For input that can be read but breaks the rules, some APIs use `422 Unprocessable Content` instead of `400`; axum's own `Json` extractor does. `409 Conflict` fits a request that clashes with what's already stored, like a duplicate key. RFC 9457 describes a standard JSON shape for errors, "problem details", if you'd rather not invent one.

## Custom Extractors

When every handler needs the same treatment of a rejection, put it in an extractor once:

```rust
struct ApiJson<T>(T);

impl<S, T> FromRequest<S> for ApiJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(value) = Json::<T>::from_request(request, state)
            .await
            .map_err(|rejection| ApiError::BadBody(rejection.body_text()))?;
        Ok(ApiJson(value))
    }
}
```

Extractors that read the body implement `FromRequest`; the ones that only need the headers, method and URI implement `FromRequestParts`, which lets them be used in any position and more than once. A `ValidJson<T>` that also runs validation is a common next step, with `T` implementing a `Validate` trait of your own, or the one from the validator or garde crates.

## Partial Success

A batch endpoint has to decide what happens when some items fail. All-or-nothing is simplest to reason about and needs a transaction in a real database. Processing each item on its own, as here, does as much as it can and reports the rest, which suits imports where one bad row shouldn't block a thousand good ones. Either way, report failures by their position in the request, and say in the response whether everything worked.

## Coming from Go

- **Validation tags.** Gin validates with struct tags, `binding:"required,min=2,max=100"`, checked by the go-playground/validator package through reflection at runtime. In Rust, the validator and garde crates offer the same thing as derive macros, checked at compile time. Writing the checks by hand, as this challenge does, shows what those macros generate, and is often clearer for rules that involve more than one field.
- **Errors.** Gin handlers write errors with `c.JSON(400, gin.H{...})` and `return`, and forgetting the `return` keeps executing the handler. A Rust handler returns the error as a value, and `?` makes the early return part of the expression.
- **Lengths.** Go's `len(s)` counts bytes, like Rust's `len()`, and `utf8.RuneCountInString(s)` counts characters, like `chars().count()`. The go-playground `min` and `max` tags count characters for strings.
- **Missing versus zero.** A Go struct can't tell a missing `price` from `0` without a pointer field. Rust's `Option` makes the difference part of the type.

## Further Reading

- [`FromRequest`](https://docs.rs/axum/latest/axum/extract/trait.FromRequest.html), in axum's documentation, and the [customize-extractor-error](https://github.com/tokio-rs/axum/tree/main/examples/customize-extractor-error) example
- [Parse, Don't Validate](https://lexi-lambda.github.io/blog/2019/11/05/parse-don-t-validate/), Alexis King
- [RFC 9457: Problem Details for HTTP APIs](https://www.rfc-editor.org/rfc/rfc9457)
- The [validator](https://docs.rs/validator/latest/validator/) and [garde](https://docs.rs/garde/latest/garde/) crates
