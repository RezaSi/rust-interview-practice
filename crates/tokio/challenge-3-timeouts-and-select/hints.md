# Hints for Timeouts and Select

## Hint 1: The Timeout Already Exists
`tokio::time::timeout(limit, work)` returns `Ok(output)` if `work` finishes in time and `Err(Elapsed)` if it doesn't. When it gives up, it drops `work`, and dropping a future is what cancels it. All that's left is turning `Elapsed` into `TimedOut`.

## Hint 2: The Shape of a Retry Loop
Keep the attempt number and the next wait in variables outside the loop. In each pass, run one attempt under a timeout and turn the outcome into either a return value or a `RetryError`. If that was the last attempt, return the error; otherwise sleep, double the wait and go around again. Checking for the last attempt before sleeping is what avoids a useless wait at the end.

## Hint 3: Doubling Without Overflow
Work out each wait from the previous one, `(wait * 2).min(max)`, rather than as `initial * 2^n`. The power of two overflows after a few dozen attempts, while the doubled wait stops growing at the maximum. `Duration::saturating_mul` covers a huge `max_backoff` as well.

## Hint 4: A Future Does Nothing Until It's Polled
`backup` is just a value until something polls it. Not starting it is as simple as not polling it until the delay has passed. Wait on the primary and on `tokio::time::sleep(delay)` with `tokio::select!`, and return if the primary wins.

## Hint 5: One Future, Two Selects
`select!` drops the futures of the branches that lose, so a primary passed in by value would be cancelled when the delay wins. Pass `&mut primary` instead. A mutable reference to a future is only a future itself when the future is `Unpin`, so pin it first:

```rust
let mut primary = std::pin::pin!(primary);
```

Then a second `select!` can race `primary` against `backup`.

## Hint 6: One Timer per Batch
A `sleep` created inside the loop starts over on every pass, which here means every time an item arrives. Create one before the loop, pin it, and move it with `deadline.as_mut().reset(Instant::now() + max_wait)` when a batch gets its first item. A precondition keeps an idle timer out of the race:

```rust
() = &mut deadline, if !current.is_empty() => { /* send the batch */ }
```
