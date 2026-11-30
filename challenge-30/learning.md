# Learning Materials for Context Management

## What Go's Context Does

In Go, `ctx context.Context` is the first parameter of almost every function that does I/O. It answers three questions for the code it reaches: should I stop (cancellation), how long do I have (a deadline), and what request am I working for (values such as a user ID or a trace ID). Cancelling a context cancels everything derived from it, which is how a server stops all the work for a request when the client goes away.

## How Rust Does It Instead

Rust has no ambient context. The same jobs are done by separate, explicit tools:

- **Cancellation:** in async code, dropping a future cancels it at its next `.await`. For signalling many tasks, `tokio_util::sync::CancellationToken` works much like this challenge's `CancelHandle`, including child tokens.
- **Deadlines:** `tokio::time::timeout(duration, future)` wraps any future; `tokio::select!` races work against a cancellation signal.
- **Values:** usually ordinary function parameters, which the compiler checks. Web frameworks keep request-scoped values in a type map such as `http::Extensions`, read in `axum` with the `Extension` extractor, and Tokio has `task_local!` for values that follow a task.

Building a `Context` by hand shows what those tools do underneath.

## A Tree of `Arc`s

```rust
struct Node {
    parent: Option<Arc<Node>>,
    // deadline, cancel state, value...
}
```

Each child holds an `Arc` to its parent. That keeps the ancestors alive for as long as any descendant needs them, lets a child look things up the chain, and never creates a cycle, because parents don't point back at their children. When the last clone of a leaf context is dropped, its node is freed, and so is every ancestor nobody else holds.

## Waiting Without Missing a Wake-Up

A thread that waits for "the context is done or the time is up" needs to sleep until something happens. A `Condvar` does that, and it has to be used carefully:

```rust
let mut guard = bell.lock.lock().unwrap();
loop {
    if let Some(reason) = ctx.err() {
        return Err(reason);
    }
    if Instant::now() >= until {
        return Ok(());
    }
    let timeout = until.saturating_duration_since(Instant::now());
    guard = bell.ring.wait_timeout(guard, timeout).unwrap().0;
}
```

Two rules make it correct:

- **Check under the lock.** `cancel` takes the same lock before recording the cancel and calling `notify_all`. If the waiter checked without the lock, a cancel could happen just after the check and just before the wait, and its notification would be lost: the lost wake-up problem.
- **Loop.** `wait` can return without a notification (a spurious wake-up), and a notification can be about some other context. The loop checks the real condition every time.

## Values Keyed by Type

```rust
let ctx = Context::background().with_value(UserId(7));
let user: Option<&UserId> = ctx.value::<UserId>();
```

Each value is stored as a `Box<dyn Any + Send + Sync>`. `Any` lets a value of any `'static` type be stored and asked about its type later: `downcast_ref::<T>()` returns `Some(&T)` if the box holds a `T`, and `None` otherwise. Using the type as the key means a lookup can't get a value of the wrong type, and wrapping values in newtypes (`struct UserId(u64)`, not a bare `u64`) keeps unrelated values from colliding. Go code uses private key types (`type userKey struct{}`) for the same reason, but has to assert the value's type on every lookup.

## Cooperative Cancellation

Nothing can stop a running thread from the outside, in Rust or in Go. `run` can stop *waiting* for a task, but the task keeps going until it returns. Real cancellation is cooperative: pass the context into the work and have the work check it, the way `process_items` checks between items. A task that ignores its context leaks a thread, just as a Go goroutine that ignores `ctx.Done()` leaks a goroutine.

Async Rust moves the checkpoints into the language: every `.await` is a point where a dropped future stops. Blocking code inside an async task still can't be interrupted, which is why long blocking calls belong in `spawn_blocking`.

## Panics in Other Threads

A panic in a spawned thread ends that thread, not the program. If `run` simply waited for a result that the panicking thread never delivered, it would wait forever. `catch_unwind` turns the panic into a value:

```rust
let outcome = panic::catch_unwind(AssertUnwindSafe(task)); // Result<T, Box<dyn Any + Send>>
// later, in the caller:
match outcome {
    Ok(value) => Ok(value),
    Err(payload) => panic::resume_unwind(payload),
}
```

`AssertUnwindSafe` is a promise that observing the task's state after a panic is fine; the task's state is thrown away here, so it is. `JoinHandle::join` reports a panic the same way, as `Err(payload)`.

## Coming from Go

If you solved this challenge in the Go track:

- **`<-ctx.Done()`** is a channel you can `select` on. Here the equivalent is a `Condvar` that cancels notify. In async Rust, it's a future you can `select!` on.
- **`defer cancel()`** releases the timer and the parent's reference to the child in Go. This design keeps neither: deadlines are checked when needed, and parents don't know their children. So dropping a handle doesn't need to cancel anything. A design that registered children with parents would want cancel-on-drop, as `CancellationToken::drop_guard` offers.
- **`ctx.Value(key)`** returns `interface{}`, and the caller asserts its type. `value::<T>()` checks the type for you and returns a reference with the right type.
- **`ctx.Err()`** in Go also never changes once set, for the same reason as here: callers may check it several times and must get the same answer.
- **Passing it around:** Go code passes `ctx` everywhere by convention. Rust code passes what each function needs: a token, a deadline, or the values themselves.

## Further Reading

- [`std::sync::Condvar`](https://doc.rust-lang.org/std/sync/struct.Condvar.html), with examples of the check-in-a-loop pattern
- [`std::any::Any`](https://doc.rust-lang.org/std/any/trait.Any.html) and [`std::panic::catch_unwind`](https://doc.rust-lang.org/std/panic/fn.catch_unwind.html)
- [`tokio_util::sync::CancellationToken`](https://docs.rs/tokio-util/latest/tokio_util/sync/struct.CancellationToken.html)
- [The Go Blog: Go Concurrency Patterns: Context](https://go.dev/blog/context)
