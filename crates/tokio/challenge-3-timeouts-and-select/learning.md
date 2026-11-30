# Learning Materials for Timeouts and Select

## Cancelling a Future Means Dropping It

A future only makes progress while something polls it. Stop polling it and drop it, and it's cancelled: the code after the `.await` it was stopped at never runs, and everything it owned is dropped, running destructors as usual. There's no exception to catch and no flag to check.

Every tool in this challenge is built on that. A timeout is a future that polls your future until a timer goes off and then drops it. `select!` polls several futures and drops the ones that didn't finish first.

One consequence is worth remembering: dropping a future only stops what that future was doing itself. A task it spawned keeps running, and a request already sent to a server is still being handled there.

## Timeouts

```rust
use tokio::time::{Duration, timeout};

match timeout(Duration::from_secs(2), fetch(url)).await {
    Ok(page) => println!("{page}"),
    Err(_elapsed) => println!("gave up after 2 seconds"),
}
```

`timeout` works with any future, so the code being timed doesn't need to know about it. `timeout_at` does the same with a deadline (an `Instant`) instead of a duration, which helps when several steps share one time budget.

## Sleeping, Deadlines and Intervals

`tokio::time::sleep(duration)` and `sleep_until(instant)` return a `Sleep` future. Use `tokio::time::Instant` rather than `std::time::Instant` with them, so that tests can pause and move Tokio's clock.

A `Sleep` can be moved to a new deadline with `reset` instead of being created again, which matters when one timer lives across many passes of a loop:

```rust
let mut deadline = std::pin::pin!(tokio::time::sleep(Duration::from_secs(1)));
// later:
deadline.as_mut().reset(Instant::now() + Duration::from_secs(5));
```

`tokio::time::interval(period)` ticks at a fixed rate. Its first tick completes immediately, and `set_missed_tick_behavior` decides what happens when ticks are late. It suits periodic work like heartbeats, not "a set time after something happened".

## `select!`

```rust
tokio::select! {
    Some(message) = messages.recv() => println!("got {message}"),
    _ = tokio::time::sleep(Duration::from_secs(1)) => println!("nothing for a second"),
}
```

`select!` polls every branch's future, and when one finishes, it drops all the others and runs that branch's handler. Some details that matter:

- When several branches are ready at once, it picks one at random, so a branch that's always ready can't starve the others. Write `biased;` as the first line to check the branches in order instead.
- A branch can have a precondition: `value = future, if condition => ...`. A branch whose condition is false isn't polled during that `select!`.
- If a branch's pattern doesn't match, like `Some(message)` when `recv` returns `None`, that branch is disabled and the `select!` keeps waiting on the others.
- When every branch is disabled, the `else => ...` branch runs. Without one, `select!` panics.

## Keeping a Future Across Selects

`select!` takes each future by value and drops the losers. To keep a future alive across several `select!`s, or across the passes of a loop, pass a mutable reference to it instead:

```rust
let download = download(url);
let mut download = std::pin::pin!(download);
let mut progress = tokio::time::interval(Duration::from_secs(1));

let file = loop {
    tokio::select! {
        file = &mut download => break file,
        _ = progress.tick() => println!("still downloading"),
    }
};
```

`&mut F` is a future only when `F` is `Unpin`, and most futures from `async` blocks and functions aren't, because they can hold references into themselves. `std::pin::pin!` pins the future where it is, on the stack, and gives back a `Pin<&mut F>`, which is `Unpin` itself. `tokio::pin!` does the same and is common in older code.

## Cancel Safety

In a loop, `select!` drops the losing futures on every pass. That's harmless when a future hasn't done anything yet, but a future that had made progress loses it. A `read_exact` that had read half of a message into its own buffer, then got dropped, takes that half with it.

Tokio's documentation says for each method whether it's cancel safe. `mpsc::Receiver::recv` is: if it's dropped before it returns a message, no message is lost. When a future isn't cancel safe, create it once outside the loop and poll it by reference, as above, so it's never dropped half-way.

## Retries and Backoff

Retrying right away is the worst thing a client can do to a server that's failing because it's overloaded. Exponential backoff doubles the wait after each failure, so a struggling server gets more breathing room the longer the trouble lasts. A few habits go with it:

- Cap the wait. Doubling 100 ms twenty times gives more than a day.
- Put a timeout on each attempt. Without one, a single hung attempt stalls the whole loop.
- Add jitter in production, a random spread to each wait, so that clients that failed at the same moment don't all retry at the same moment. This challenge leaves it out so the tests can check exact times.
- Only retry operations that are safe to repeat. Fetching a page twice is fine; charging a card twice isn't, unless the request carries an idempotency key.

## Hedged Requests

When most responses are fast and a few are very slow, waiting for the slow one dominates the latency users see. A hedged request sends a second copy, to another replica, if the first hasn't answered within about the time most requests take, and uses whichever answer arrives first. It costs a few percent of extra requests and cuts the slowest responses a lot. Google described the technique in "The Tail at Scale".

## Coming from Go

- **Timeouts.** In Go you'd write `ctx, cancel := context.WithTimeout(ctx, 2*time.Second)` and pass `ctx` down, and the code below has to check `ctx.Done()` or pass it to calls that do. Code that ignores the context keeps running. In Rust you wrap the future from the outside, and dropping it stops it at its next `.await`, whether or not its author thought about cancellation.
- **`select`.** `select { case m := <-messages: ... case <-time.After(time.Second): ... }` becomes `tokio::select!` with the same shape. Both pick at random among ready cases. Go's `select` only works on channel operations, while `tokio::select!` works on any future: a timer, a task's `JoinHandle`, an HTTP request.
- **What happens to the losers.** In Go, the cases that aren't chosen never happened; a channel operation doesn't start until its case is picked. In Rust, the losing futures may have been running and are dropped, which is why cancel safety is a Rust concern and not a Go one.
- **Timers.** A `time.Timer` reused with `Reset` maps to a pinned `Sleep` and `reset`. Before Go 1.23, using `Reset` safely meant calling `Stop` and draining the channel first; a `Sleep` has no channel to drain.
- **Disabling a case.** A Go batching loop typically turns its timer case off by setting the timer channel to `nil` while there's no batch. The `, if condition` precondition on a `select!` branch does the same job.

## Further Reading

- [The Tokio tutorial: Select](https://tokio.rs/tokio/tutorial/select)
- [`tokio::select!`](https://docs.rs/tokio/latest/tokio/macro.select.html), including its section on cancellation safety
- [`tokio::time`](https://docs.rs/tokio/latest/tokio/time/index.html)
- [The Tail at Scale](https://research.google/pubs/the-tail-at-scale/), Jeffrey Dean and Luiz André Barroso
- [Exponential Backoff and Jitter](https://aws.amazon.com/blogs/architecture/exponential-backoff-and-jitter/), AWS Architecture Blog
