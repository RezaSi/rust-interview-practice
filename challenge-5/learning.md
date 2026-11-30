# Learning Materials for HTTP Authentication Middleware

## Handlers Are Just Functions

Strip away the framework and a web handler is a function from a request to a response. A middleware is a function that takes a handler and returns a new handler, usually one that does something before and/or after calling the original. Every Rust web framework (axum, actix-web, warp) is built on that idea, with more elaborate types.

## Closures and the `Fn` Traits

A closure is an anonymous function that can capture variables from where it's defined:

```rust
let greeting = String::from("Hello");
let greet = |name: &str| format!("{greeting}, {name}!");
assert_eq!(greet("Ferris"), "Hello, Ferris!");
```

Every closure implements one or more of three traits, depending on what it does with what it captured:

| Trait | The closure... | Can be called |
|-------|----------------|---------------|
| `Fn` | only reads its captures | any number of times, even concurrently |
| `FnMut` | modifies its captures | many times, but needs `&mut` access |
| `FnOnce` | consumes its captures | once |

A handler is called for every request, possibly from several threads at once, so it has to be `Fn`.

## Trait Objects: `Box<dyn Fn(...)>`

Every closure has its own anonymous type, and those types have different sizes. To store different closures in the same `HashMap`, or return "some handler" from a function, you need one common type. A trait object provides it: `dyn Fn(&Request) -> Response` means "some type implementing this trait", and `Box` puts it on the heap so it has a known size:

```rust
type Handler = Box<dyn Fn(&Request) -> Response + Send + Sync>;

let handlers: Vec<Handler> = vec![
    Box::new(|_: &Request| Response::ok("one")),
    Box::new(|_: &Request| Response::ok("two")),
];
```

The `+ Send + Sync` part matters for servers: it promises the handler can be moved to and shared between threads, which a multi-threaded server will do.

The alternative is generics (`fn auth<H: Fn(&Request) -> Response>(next: H) -> impl Fn(&Request) -> Response`), which avoids the heap allocation and the dynamic call. It's what frameworks use internally, but the types get complicated fast and you can't put differently-typed handlers into one map. A boxed closure is the simple, flexible choice.

## `move` and Ownership

A middleware returns a closure that must outlive the function that created it, so the closure has to *own* the handler it wraps:

```rust
fn with_prefix(next: Handler, prefix: String) -> Handler {
    Box::new(move |request: &Request| {
        let mut response = next(request);
        response.body = format!("{prefix}{}", response.body);
        response
    })
}
```

Without `move`, the closure would try to borrow `next` and `prefix`, and the compiler would point out that they're dropped when `with_prefix` returns.

## Sharing State Between Requests

A closure that's `Fn` can't modify its captures directly. Mutable state that every request touches, like a log, a counter or a cache, goes behind shared ownership and a lock:

```rust
let hits = Arc::new(Mutex::new(0u64));
let counter = Arc::clone(&hits);
let handler: Handler = Box::new(move |_: &Request| {
    *counter.lock().unwrap() += 1;
    Response::ok("counted")
});
```

`Arc` lets the closure and the outside world both hold the same value; `Mutex` makes changing it from several threads safe. For a simple counter, `AtomicU64` would avoid the lock entirely.

## Middleware Order

Wrapping handlers builds layers, like an onion. A request passes through the outermost layer first:

```rust
let app = logging(auth(handler)); // log -> auth -> handler
```

Here every request is logged, including the rejected ones. Swap them, `auth(logging(handler))`, and rejected requests never reach the logger. Neither is wrong, but you should choose on purpose. Logging outside auth helps you notice attacks; logging inside it keeps noise out.

## A Few Security Notes

- Compare secrets in constant time in real code. `==` on strings returns as soon as a byte differs, and that timing can leak how much of a guess was right. The [`subtle`](https://docs.rs/subtle) crate provides constant-time comparison.
- Never write tokens or passwords to logs. The logging middleware here logs the method, path and status only.
- Real services usually validate signed tokens (JWT) or look up a session, instead of comparing against one shared secret. The axum crate track builds that.

## In Real Projects

axum lets you write middleware as an async function with `axum::middleware::from_fn`, and underneath it uses `tower`'s `Service` and `Layer` traits: a `Service` is a handler, a `Layer` wraps one service in another. Once you've written `auth_middleware` by hand, those types read much less like magic.

## Coming from Go

If you solved this challenge in the Go track:

- **Same shape:** Go's `func AuthMiddleware(next http.Handler) http.Handler` is `fn auth_middleware(next: Handler) -> Handler`. `http.HandlerFunc` exists to turn a function into a `Handler`; in Rust any closure with the right signature already implements `Fn`, so boxing it is enough.
- **Returning instead of writing:** Go handlers write to an `http.ResponseWriter`. A well-known Go bug is calling `http.Error(w, "unauthorized", 401)` and forgetting the `return`, so `next.ServeHTTP` runs anyway. When the middleware has to *return* a response, as it does here, there's no way to send a 401 and also fall through to the handler.
- **Header names:** Go's `r.Header.Get` canonicalizes names (`x-auth-token` becomes `X-Auth-Token`). Here you handle case-insensitivity yourself; in axum the `http` crate's `HeaderMap` does it for you.
- **Shared state:** Go closures can capture and mutate anything, and the race detector may or may not catch it. In Rust, state shared by a handler that runs on many threads has to be `Sync`, so you reach for `Arc<Mutex<_>>` or atomics up front.

## Further Reading

- [The Rust Book: Closures](https://doc.rust-lang.org/book/ch13-01-closures.html)
- [The Rust Book: Using Trait Objects That Allow for Values of Different Types](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)
- [The Rust Book: Shared-State Concurrency](https://doc.rust-lang.org/book/ch16-03-shared-state.html)
- [axum's middleware documentation](https://docs.rs/axum/latest/axum/middleware/index.html)
