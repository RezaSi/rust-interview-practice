# Learning Materials for Rate Limiter

## Why Rate Limit

A rate limiter caps how often something happens: requests per user to an API, logins per IP address, calls from your service to a partner's API with its own quota. Without one, a single busy client, or a bug in a retry loop, can use up a server's capacity for everyone else.

## Token Bucket

Picture a bucket that holds up to `burst` tokens and gets `rate` new tokens per second. A request takes a token, or `n` tokens for a bigger request; if there aren't enough, it's refused or has to wait. The burst decides how many requests can arrive at once, and the rate decides the long-run average.

There's no need for a timer that adds tokens. Work them out when the bucket is used:

```
tokens = min(burst, tokens + seconds_since_last_update * rate)
```

The token bucket is the most widely used algorithm. Go's `golang.org/x/time/rate`, Nginx's `limit_req` and most API gateways use it or a close variant. The leaky bucket is essentially the same idea seen from the other side, and GCRA (generic cell rate algorithm) is a version that stores a single timestamp instead of a token count.

## Fixed Window

Count requests per window of time and reset the count when a new window starts. It's the simplest algorithm, and easy to do in a shared store such as Redis with an increment and an expiry. Its weakness is the boundary:

```
limit 3 per 100 ms
        window 1         window 2
|------------------xxx|xxx------------------|
                  99 ms 101 ms
```

Six requests got through in 2 ms, twice the limit.

## Sliding Window

A sliding window log remembers when each recent request was allowed and counts the ones inside the last `window`. That's exact and has no boundary problem, at the cost of memory proportional to the limit. A sliding window counter approximates it with two fixed windows: the current count plus the previous window's count, weighted by how much of the previous window still overlaps. It needs only two numbers.

Old entries have to be removed. A log that only grows still gives correct answers, but it leaks memory, and every check gets slower.

## Counting Exactly

Floating-point numbers can't represent most decimal fractions exactly:

```rust
let mut tokens = 0.0;
for _ in 0..10 {
    tokens += 0.1;
}
assert!(tokens < 1.0); // 0.9999999999999999
```

A token bucket that adds 0.1 tokens every 50 ms therefore never quite gets to the token it should have after 500 ms. The fix is fixed-point arithmetic: count in small integer units. With a billion "nanopermits" to the permit, a rate of `rate` permits per second is exactly `rate` nanopermits per nanosecond, and `Duration::as_nanos` gives the elapsed time as an integer:

```rust
let added = elapsed.as_nanos() * u128::from(rate); // exact
```

Rounding direction matters when converting back. A wait computed from missing nanopermits must round up (`u128::div_ceil`), or the caller wakes a nanosecond too early and finds the permit not quite there.

## Testing Code That Depends on Time

Tests that sleep for real are slow, and flaky on a loaded CI machine: "expected about 100 ms, got 230 ms". Passing the clock in, as these limiters do, fixes both problems. A `ManualClock` only moves when the test moves it, and its `sleep` moves it instead of waiting, so a test can assert that a wait took exactly 100 ms and still finish in microseconds. In async Rust, Tokio offers the same thing built in: `tokio::time::pause()` freezes time, and sleeping futures fast-forward it.

## Default Methods

`wait_n` is a default method: written once in the trait, in terms of the methods every limiter must implement.

```rust
fn wait_n(&self, n: u32, timeout: Duration) -> Result<(), WaitError> {
    // uses self.time_until, self.allow_n and self.clock()
}
```

Every implementation gets it for free and can still override it if it knows better. It works through trait objects too: a `Box<dyn RateLimiter>` calls the default `wait_n`, which calls the box's own `time_until`.

## Sharing a Limiter Between Threads

`RateLimiter: Send + Sync` makes "shareable between threads" part of the contract, and the compiler checks it: a limiter that kept its state in a `RefCell` wouldn't compile. In Rust, a `Mutex` owns the data it protects, so the state can only be reached through the guard that `lock()` returns.

The classic bug with any lock is check-then-act: read the available permits under one lock, decide, then take them under another. Two threads can both read "1 left" and both take it. Holding one guard across the check and the update makes them one atomic step.

A single lock limits throughput when many threads hit one limiter. High-performance limiters use atomics instead: GCRA fits its whole state in one `AtomicU64`, updated with a compare-and-swap loop.

## Waiting and Cancelling

Go's `Wait(ctx)` gives up when the context is cancelled or its deadline would pass. This challenge passes a `timeout` instead, and like `x/time/rate`, `wait_n` gives up immediately if the wait would be too long rather than sleeping first and failing later. In async Rust, waiting would be `tokio::time::sleep(delay).await`, and cancelling would simply be dropping the future, with no context object needed.

## Parse, Don't Validate

Go's configuration uses `Algorithm string`, so every use of it has to handle typos. Here the string is parsed once, through `FromStr`, into an `Algorithm` enum, and `new_limiter` checks the numbers before building anything. After that, the type system guarantees the rest of the program only ever sees valid algorithms. This "parse, don't validate" style is common in Rust: turn unchecked input into a type that can only hold valid values, as early as possible.

## In Real Projects

- The `governor` crate implements GCRA, with keyed limiters for "per user" limits.
- `tower` has rate-limiting and concurrency-limiting layers that plug into `axum` and other servers built on it.
- When several servers share one limit, the state has to live somewhere shared, usually Redis, updated atomically with a Lua script or a single command.

## Coming from Go

If you solved this challenge in the Go track:

- **`x/time/rate`:** Go's standard token bucket keeps its tokens as a `float64`, so it can drift in exactly the way the tests here catch.
- **Time in tests:** Go tests often call `time.Sleep` and allow a range of results. Injecting a clock, as here, makes them exact and fast in either language.
- **Mutexes:** Go's `sync.Mutex` sits next to the data it guards, and nothing stops code from touching that data without locking. Rust's `Mutex<T>` owns the data, so the only way in is through `lock()`.
- **Context:** `context.Context` becomes a timeout parameter in blocking code, or dropping a future in async code.
- **Configuration:** `Algorithm: "token_bucket"` as a string becomes an enum parsed with `FromStr`, and invalid values come back as a typed `ConfigError`.

## Further Reading

- [`golang.org/x/time/rate`](https://pkg.go.dev/golang.org/x/time/rate), the Go token bucket, for comparison
- [The `governor` crate](https://docs.rs/governor)
- [`std::sync::Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html) and [`std::str::FromStr`](https://doc.rust-lang.org/std/str/trait.FromStr.html)
- [Token bucket on Wikipedia](https://en.wikipedia.org/wiki/Token_bucket) and [generic cell rate algorithm on Wikipedia](https://en.wikipedia.org/wiki/Generic_cell_rate_algorithm)
- [Parse, don't validate](https://lexi-lambda.github.io/blog/2019/11/05/parse-don-t-validate/), Alexis King
