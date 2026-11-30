# Learning Materials for Microservices with gRPC-Style Services

## What gRPC Actually Gives You

gRPC bundles several ideas together:

1. **A contract:** services and messages are defined in a `.proto` file, and code for servers and clients is generated from it.
2. **A transport:** binary messages (protobuf) over HTTP/2.
3. **Conventions:** a fixed set of status codes, metadata (headers) on every call, deadlines, and interceptors.

This challenge implements the third part by hand and replaces the first two with Rust traits and channels. The interesting design decisions are all in that third part.

## Status Codes

A gRPC error is a code plus a message. The code is for programs, the message is for people:

| Code | Meaning | Should the client retry? |
|------|---------|--------------------------|
| `InvalidArgument` | the request is wrong, whatever the state of the system | no, fix the request |
| `NotFound` | the thing doesn't exist | no |
| `PermissionDenied` | the caller is known but not allowed | no |
| `Unauthenticated` | the caller couldn't be identified | after fixing credentials |
| `ResourceExhausted` | out of stock, out of quota | maybe later |
| `Unavailable` | the service is down or unreachable | yes, with backoff |

Choosing the right code isn't pedantry: a client retrying on `InvalidArgument` hammers a service for nothing, and a client that never retries `Unavailable` fails on every deploy. Keep the code machine-readable and put the details in the message.

## Services as Traits

```rust
pub trait UserService {
    fn get_user(&self, id: u64) -> Result<User, Status>;
}
```

Every implementation (in-memory, remote client, a mock in a test) can be passed where a `UserService` is expected. `OrderService<U: UserService, P: ProductService>` is generic, so the compiler generates a version for each combination it's used with and calls the methods directly. The unit tests use the in-memory services; the integration tests use the remote clients. The order logic is the same code in both.

## The Transport: An Actor with Closures as Messages

`Remote<S>` owns the service on a dedicated thread. Nothing else can touch the service, so it needs no locks. Each call is a message: a boxed closure saying what to do with the service, carrying its own reply channel:

```rust
type Job<S> = Box<dyn FnOnce(&S, &[Box<dyn Interceptor>]) + Send>;

let (reply, answer) = mpsc::channel();
jobs.send(Box::new(move |service, interceptors| {
    let result = /* interceptors, then */ handler(service);
    let _ = reply.send(result);
}))?;
let result = answer.recv_timeout(Duration::from_secs(5));
```

That's why the client closures must be `Send + 'static`: they travel to another thread and may outlive the stack frame that created them. Copy arguments in with `move` instead of borrowing. This pattern (one owner, requests in, replies out) is called an *actor*, and it's how a lot of async Rust code manages state too, with tokio channels instead of std ones.

Failure modes show up naturally: if the service thread has stopped, `send` fails; if it never answers, `recv_timeout` gives up. Both become `Unavailable`, as a network failure would.

## Interceptors

Logging, authentication, metrics and tracing apply to every method. Writing them once as interceptors keeps them out of the business logic:

```rust
pub trait Interceptor: Send + Sync {
    fn intercept(&self, call: &CallInfo) -> Result<(), Status>;
}
```

Order matters. With `[auth, logging]`, rejected calls never reach the logger; with `[logging, auth]`, every attempt is logged, including the rejected ones, which is what you'd want for spotting attacks. Either can be right; decide on purpose.

## Errors Across Service Boundaries

A remote call can fail in two different ways:

- **The service said no:** `NotFound`, `PermissionDenied`, ... A meaningful answer that should usually go back to the caller unchanged.
- **The service couldn't be reached:** `Unavailable`, deadline exceeded. Says nothing about the request itself.

`?` propagates both unchanged, which is right for `create_order`. A real system adds deadlines on every call, and retries with backoff, but only for idempotent methods. Retrying a non-idempotent "create order" after a timeout can create it twice.

## In Real Projects

- [tonic](https://docs.rs/tonic) is the standard gRPC implementation for Rust. A build script generates a server trait and a client struct from your `.proto` file; you implement the trait (`async fn get_user(...) -> Result<Response<User>, tonic::Status>`) and call the client. `tonic::Status` and `tonic::Code` are the real versions of this challenge's types, and interceptors are `tower` layers.
- [tarpc](https://docs.rs/tarpc) defines RPC services directly as Rust traits, without `.proto` files, when both sides are Rust.

## Coming from Go

If you solved this challenge in the Go track:

- **Status:** `status.Errorf(codes.NotFound, "user %d not found", id)` corresponds to `Status::new(Code::NotFound, format!("user {id} not found"))`, and `status.Code(err)` to `err.code`. Rust gets the code without type-asserting, because `Status` is the error type.
- **Interfaces:** Go's `OrderService` holds interface values and dispatches at runtime. Rust's generic `OrderService<U, P>` resolves the calls at compile time; `Box<dyn UserService>` would be the dynamic equivalent.
- **Interceptors:** grpc-go's `UnaryServerInterceptor` receives the request and a `handler` to call. Here the interceptor only decides yes or no and `Remote` calls the handler, which keeps each interceptor small.
- **Metadata:** Go reads `metadata.FromIncomingContext(ctx)`; here the token travels in `CallInfo`.
- **Codegen:** both ecosystems generate client and server code from `.proto` files: `protoc-gen-go-grpc` in Go, a tonic build script in Rust.

## Further Reading

- [gRPC status codes](https://grpc.io/docs/guides/status-codes/)
- [tonic documentation](https://docs.rs/tonic)
- [Tokio tutorial: Channels](https://tokio.rs/tokio/tutorial/channels), the same actor pattern with async channels
- [The Rust Book: Using Message Passing to Transfer Data Between Threads](https://doc.rust-lang.org/book/ch16-02-message-passing.html)
