[View the Scoreboard](SCOREBOARD.md)

# Challenge 20: Circuit Breaker Pattern

## Problem Statement

When a service you depend on starts failing, calling it again and again makes things worse: your requests pile up waiting for timeouts and the struggling service gets no room to recover. A circuit breaker wraps those calls and, after enough failures, stops making them for a while.

It has three states:

- **Closed:** calls go through. Consecutive failures are counted.
- **Open:** calls fail immediately without running. After a timeout, the breaker lets a few trial calls through.
- **Half-open:** a limited number of trial calls run. If all of them succeed, the circuit closes; if one fails, it opens again.

Time comes from a `Clock` you pass in, so the tests can move time forward with a `ManualClock` instead of sleeping.

## Types and Function Signatures

```rust
pub struct Config {
    pub trip_after: u64,        // consecutive failures that open the circuit
    pub open_timeout: Duration, // how long the circuit stays open
    pub half_open_trials: u64,  // trial calls in the half-open state
}

pub enum State { Closed, Open, HalfOpen }

pub struct Metrics { pub requests: u64, pub successes: u64, pub failures: u64, pub consecutive_failures: u64 }

pub enum CallError<E> { Open, TooManyRequests, Inner(E) }    // Display and Error are provided

pub trait Clock: fmt::Debug + Send + Sync { fn now(&self) -> Instant; }
// SystemClock and ManualClock are provided

impl<C: Clock> CircuitBreaker<C> {
    pub fn with_clock(config: Config, clock: C) -> Self
    pub fn on_state_change(self, hook: impl Fn(State, State) + Send + Sync + 'static) -> Self   // provided
    pub fn call<T, E>(&self, operation: impl FnOnce() -> Result<T, E>) -> Result<T, CallError<E>>
    pub fn state(&self) -> State
    pub fn metrics(&self) -> Metrics
}
// CircuitBreaker::new(config) uses the system clock and is provided
```

Add whatever fields you need to `CircuitBreaker`. Everything takes `&self`, so one breaker can be shared between threads.

## Requirements

**States**

1. A new breaker is closed. In the closed state every call runs. A success resets the consecutive failure count; when it reaches `trip_after`, the circuit opens.
2. While open, `call` returns `CallError::Open` without running the operation.
3. Once `open_timeout` has passed since the circuit opened, it's half-open. `state()` reports that too, even if no call has been made since.
4. In the half-open state at most `half_open_trials` calls are let through. Further calls get `CallError::TooManyRequests` without running. When that many trials have succeeded, the circuit closes. If a trial fails, it opens again, and the timeout starts over from that failure.

**Metrics**

5. `requests` counts calls whose operation was allowed to run; rejected calls don't count. `successes`, `failures` and `consecutive_failures` count outcomes. All four are reset to zero when the circuit closes.

**Callbacks**

6. The hook from `on_state_change` is called with `(from, to)` after every state change, in order.

**Concurrency**

7. The operation must run *without* holding the breaker's lock. While one call is waiting on a slow service, other threads must still be able to call `state()`, `metrics()` and `call()`.
8. A call that started before the state changed doesn't affect the new state when it finishes. For example, a slow call that started while the circuit was closed and succeeds after it opened must not count as a success. The caller still gets its result.

## Sample Usage

```rust
let breaker = CircuitBreaker::new(Config {
    trip_after: 5,
    open_timeout: Duration::from_secs(30),
    half_open_trials: 3,
})
.on_state_change(|from, to| eprintln!("circuit breaker: {from:?} -> {to:?}"));

match breaker.call(|| http_get("https://api.example.com/data")) {
    Ok(body) => println!("{body}"),
    Err(CallError::Open | CallError::TooManyRequests) => println!("using cached data"),
    Err(CallError::Inner(error)) => println!("request failed: {error}"),
}
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 20` from the repository root. It copies the starter code to `challenge-20/submissions/<your-username>/solution.rs`.
- **Implement** `with_clock`, `call`, `state` and `metrics`, adding the fields you need.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-20/submissions/<your-username>
cargo test
```

Or from the `challenge-20/` directory:

```bash
./run_tests.sh <your-username>
```
