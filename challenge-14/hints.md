# Hints for Microservices with gRPC-Style Services

## Hint 1: Status Errors in One Expression
`HashMap::get` returns an `Option`. `.cloned().ok_or_else(|| Status::new(Code::NotFound, format!("user {id} not found")))` turns it into the `Result` the trait wants. Check the `id == 0` case first.

## Hint 2: Reuse Your Own Methods
`validate_user` is `get_user` plus one field: `Ok(self.get_user(id)?.active)`. The `?` keeps the `NotFound` and `InvalidArgument` errors from `get_user`.

## Hint 3: What `Remote::call` Wants
`call` takes a `CallInfo` and a closure that runs on the service thread and receives `&S`. The closure must be `'static`, so it can't borrow from the client: copy the arguments into it with `move`.

```rust
self.remote.call(
    CallInfo { method: "UserService/GetUser", token: self.token.clone() },
    move |users| users.get_user(id),
)
```

A small helper that builds the `CallInfo` from a method name keeps the four client methods to one line each.

## Hint 4: Interceptors
`call.token.as_deref()` turns an `Option<String>` into an `Option<&str>`, which you can compare directly with `Some(self.token.as_str())`. The logging interceptor locks the mutex, pushes the method name, and returns `Ok(())`.

## Hint 5: Orchestration
`create_order` is a sequence of checks, each of which either returns an error or continues. `?` passes the services' errors through unchanged, including `Unavailable` when a remote service is down. That's why the order service doesn't need to know whether it's talking to local or remote services.

## Hint 6: Ids and Totals
Only successful orders are stored, so `self.orders.len() as u64 + 1` is the next id. Multiply with `u64::from(quantity)` so the arithmetic happens in `u64`.
