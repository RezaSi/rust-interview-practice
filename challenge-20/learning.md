# Learning Materials for Circuit Breaker Pattern

## Why Circuit Breakers Exist

When a dependency slows down, every caller waits for its timeout. Threads, connections and memory pile up behind those waits, and the caller starts failing too: a cascading failure. Retrying makes it worse, because the struggling service gets more load at the worst moment.

A circuit breaker notices the failures and stops calling for a while. Callers fail fast with a clear error (and can fall back to cached data or a default), and the dependency gets time to recover. After a timeout, a few trial calls test whether it's back.

## State Machines as Enums

The three states and the rules for moving between them are a state machine. Rust's enums and `match` make the transitions explicit:

```rust
match inner.state {
    State::Closed => Ok(()),
    State::Open => Err(CallError::Open),
    State::HalfOpen if inner.trials_started < limit => Ok(()),
    State::HalfOpen => Err(CallError::TooManyRequests),
}
```

The compiler makes sure every state is handled. Routing every transition through one function (change the state, reset what needs resetting, record the change) keeps the rules from drifting apart as the code grows.

Data that only makes sense in one state, like the time the circuit opened, can also live *inside* the variant: `State::Open { since: Instant }`. Then it can't be read in the wrong state.

## Never Hold a Lock While Calling Out

The breaker protects shared state with a `Mutex`, but the operation it wraps might take seconds:

```rust
// Wrong: every other caller waits for this one's network call.
let mut inner = self.inner.lock().unwrap();
let result = operation();

// Right: decide, release, call, then lock again to record.
let generation = { /* lock, decide, unlock */ };
let result = operation();
{ /* lock, record if the generation is unchanged */ }
```

The same applies to callbacks: user code run while you hold a lock can block for a long time or call back into you and deadlock. Collect what to report, drop the guard, then call it.

## Generations

Releasing the lock creates a window: by the time a slow call returns, the circuit may have opened, or even closed and reopened. Recording that late result could undo a decision made in the meantime. A generation number, incremented on every state change and remembered when the call started, lets you tell whether the result still belongs to the current period. The same trick appears in caches (versioned entries), optimistic locking in databases, and the ABA problem in lock-free code.

## Injecting Time

Code that calls `Instant::now()` directly can only be tested by sleeping, which makes tests slow and flaky. Passing a `Clock` lets tests move time explicitly:

```rust
let clock = ManualClock::new();
let breaker = CircuitBreaker::with_clock(config, clock.clone());
clock.advance(Duration::from_secs(30)); // instant, deterministic
```

`CircuitBreaker<C: Clock = SystemClock>` uses a default type parameter, so production code writes `CircuitBreaker` and never thinks about clocks. In async code, tokio's paused test clock (`#[tokio::test(start_paused = true)]`) does this for `tokio::time` automatically.

## Generic Error Types

`call` is generic over the operation's success type `T` and error type `E`, and wraps errors in `CallError<E>`. The breaker never needs to know what `E` is; it just has to tell "the operation failed" (`Inner(e)`) apart from "I didn't run it" (`Open`, `TooManyRequests`). Implementing `std::error::Error` for `CallError<E>` only where `E: Error` (`impl<E: Error + 'static> Error for CallError<E>`) keeps it usable with any error type while still fitting into `?` and `Box<dyn Error>` when it can.

## In Real Projects

In async Rust services, resilience usually comes from `tower` middleware: timeouts, rate limits, load shedding and retries are layers you stack around a service, and there are tower-compatible circuit breaker crates. The ideas in this challenge (fail fast, lazy timeouts, no locks across calls) carry over directly.

## Coming from Go

If you solved this challenge in the Go track:

- **Interfaces vs generics:** Go's `Call(ctx, func() (interface{}, error)) (interface{}, error)` loses the result type and needs a type assertion afterwards. The generic `call<T, E>` returns exactly the type the operation returned.
- **Errors:** `ErrCircuitBreakerOpen` and `ErrTooManyRequests` are sentinel values checked with `errors.Is`. Here they're variants of `CallError`, next to `Inner(e)`, and a `match` handles all three.
- **Locks:** the Go version uses `sync.Mutex` and the same rule applies: don't hold it while running the operation. The race detector won't flag holding it too long, but your latency graphs will.
- **Time:** `time.Now()` inside the breaker makes the Go version's tests sleep. A clock interface fixes that in Go too.
- **Well-known library:** `sony/gobreaker` is the usual Go implementation, and its generation counter is where the idea in requirement 8 comes from.

## Further Reading

- [Martin Fowler: CircuitBreaker](https://martinfowler.com/bliki/CircuitBreaker.html)
- [Microsoft Azure Architecture Center: Circuit Breaker pattern](https://learn.microsoft.com/en-us/azure/architecture/patterns/circuit-breaker)
- [The Rust Book: Shared-State Concurrency](https://doc.rust-lang.org/book/ch16-03-shared-state.html)
- [tower](https://docs.rs/tower), the middleware layer most async Rust services build on
