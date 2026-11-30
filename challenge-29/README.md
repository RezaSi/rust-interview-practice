[View the Scoreboard](SCOREBOARD.md)

# Challenge 29: Rate Limiter

## Problem Statement

A rate limiter decides whether a request can go ahead now, has to wait, or should be turned away. APIs use one to protect themselves, and clients use one to stay under somebody else's limits. Implement three classic algorithms behind one trait:

1. **Token bucket:** a bucket holds up to `burst` permits and refills at `rate` permits per second. Each request takes permits out. Short bursts are fine, but the long-run average can't exceed the rate.
2. **Fixed window:** count requests in consecutive windows (`[0, 100 ms)`, `[100 ms, 200 ms)`, and so on) and allow up to `limit` in each. Simple and cheap, but a burst at the end of one window and another at the start of the next let twice the limit through at once.
3. **Sliding window:** allow at most `limit` permits in any stretch of time `window` long, by remembering when each recent permit was granted. No bursts at boundaries.

Then write `wait_n`, which blocks until permits are available, once, for all three; and `new_limiter`, which builds a limiter from a configuration and rejects invalid ones.

## Time Is Injected

Every limiter reads the time from a `Clock`. `SystemClock` is the real one. `ManualClock` only moves when told to, and sleeping on it moves it forward instantly instead of waiting. That's how the tests check exact timings, like "the next permit arrives after exactly 100 ms", without waiting and without failing on a busy machine. Never call `Instant::now()` or `thread::sleep` yourself: go through the limiter's clock.

## Types and Function Signatures

The starter code provides `Clock`, `SystemClock`, `ManualClock`, `Metrics`, `WaitError`, `ConfigError`, `Config`, `Algorithm` and the `RateLimiter` trait:

```rust
pub trait RateLimiter: Send + Sync {
    fn allow_n(&self, n: u32) -> bool;
    fn time_until(&self, n: u32) -> Option<Duration>;
    fn limit(&self) -> u32;
    fn burst(&self) -> u32;
    fn reset(&self);
    fn metrics(&self) -> Metrics;
    fn clock(&self) -> &dyn Clock;

    fn allow(&self) -> bool {
        self.allow_n(1)
    }
    fn wait_n(&self, n: u32, timeout: Duration) -> Result<(), WaitError> {
        // You write this one.
    }
    fn wait(&self, timeout: Duration) -> Result<(), WaitError> {
        self.wait_n(1, timeout)
    }
}
```

You implement:

```rust
impl<C: Clock> TokenBucket<C> {
    pub fn with_clock(rate: u32, burst: u32, clock: C) -> Self
}
impl<C: Clock> FixedWindow<C> {
    pub fn with_clock(limit: u32, window: Duration, clock: C) -> Self
}
impl<C: Clock> SlidingWindow<C> {
    pub fn with_clock(limit: u32, window: Duration, clock: C) -> Self
}
// RateLimiter for all three, the default wait_n method, and:

impl FromStr for Algorithm
pub fn new_limiter<C: Clock + 'static>(config: &Config, clock: C) -> Result<Box<dyn RateLimiter>, ConfigError>
```

`TokenBucket::new(rate, burst)`, `FixedWindow::new` and `SlidingWindow::new` are provided and use the `SystemClock`. The limiter structs start with a placeholder field, `_marker`; replace it with the fields your design needs.

## Behavior

- **`allow_n(n)`** takes `n` permits if all of them are available now; otherwise it takes none and returns `false`. It never blocks, and every call counts in `metrics()` as allowed or denied.
- **`time_until(n)`** says how long until `n` permits would be available if nothing else took any: zero if they're available now, `None` if `n` is more than the limiter ever grants at once.
- **`wait_n(n, timeout)`** takes `n` permits, sleeping on the limiter's clock until they're available. It returns `WaitError::ExceedsBurst` if they never can be, and `WaitError::Timeout` immediately, without sleeping, if they wouldn't be available within `timeout`. Waiting exactly `timeout` is fine.
- **`limit()`** is permits per second for the token bucket and permits per window for the others. **`burst()`** is the bucket's size, or the window's limit.
- **`reset()`** makes the limiter behave like a new one (a full bucket, an empty window) and clears the metrics.
- **The token bucket** starts full and refills continuously. Parts of a permit count: at 10 per second, 350 ms adds three and a half permits, and the half is still there later. The count has to be exact: 2 permits per second, checked every 50 ms, is exactly one permit after 500 ms, which adding up floating-point numbers gets wrong.
- **The fixed window's** windows start when the limiter is created, by its clock: `[0, window)`, `[window, 2 * window)`, and so on.
- **The sliding window** counts a permit granted at time `t` until `t + window`, then forgets it, so its memory stays bounded.
- **`Algorithm`** parses from `"token_bucket"`, `"sliding_window"` and `"fixed_window"`. Anything else, different capitalization included, is `ConfigError::UnknownAlgorithm` with the text that was given.
- **`new_limiter`** returns `ZeroRate` when `rate` is 0, `ZeroBurst` for a token bucket whose `burst` is 0, and `ZeroWindow` for a window limiter whose `window` is zero. Settings an algorithm doesn't use are ignored.

## Requirements

1. Limiters are shared between threads (`RateLimiter: Send + Sync`), so their state lives behind a `Mutex`, and checking for permits and taking them happen under the same lock.
2. `wait_n` is written once, in the trait, using only the other trait methods.
3. All reading of the time and all sleeping go through the injected clock.

## Sample Input and Output

### Sample Input 1

```
let clock = ManualClock::new();
let bucket = TokenBucket::with_clock(10, 5, clock.clone());
(0..10).filter(|_| bucket.allow()).count()
clock.advance(Duration::from_millis(100));
bucket.allow()
```

### Sample Output 1

```
5
true
```

### Sample Input 2

```
let clock = ManualClock::new();
let limiter = SlidingWindow::with_clock(2, Duration::from_millis(100), clock.clone());
limiter.allow();
clock.advance(Duration::from_millis(40));
limiter.allow();
limiter.time_until(1)
limiter.time_until(2)
```

### Sample Output 2

```
Some(60ms)
Some(100ms)
```

### Sample Input 3

```
let clock = ManualClock::new();
let bucket = TokenBucket::with_clock(10, 1, clock.clone());
bucket.allow();
bucket.wait(Duration::from_millis(50))
bucket.wait(Duration::from_secs(1))
```

### Sample Output 3

```
Err(Timeout)
Ok(())
```

### Sample Input 4

```
"token_bucket".parse::<Algorithm>()
"leaky_bucket".parse::<Algorithm>()
```

### Sample Output 4

```
Ok(TokenBucket)
Err(UnknownAlgorithm("leaky_bucket"))
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 29` from the repository root. It copies the starter code to `challenge-29/submissions/<your-username>/solution.rs`.
- **Implement** the three limiters, `wait_n`, `Algorithm::from_str` and `new_limiter`.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-29/submissions/<your-username>
cargo test
```

Or from the `challenge-29/` directory:

```bash
./run_tests.sh <your-username>
```
