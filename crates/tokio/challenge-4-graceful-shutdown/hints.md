# Hints for Graceful Shutdown

## Hint 1: A `JoinSet` Holds the Handlers
Spawn every handler into a `tokio::task::JoinSet`. It can wait for the next handler to end (`join_next`), say how many it holds (`len`) and abort all of them (`abort_all`), which is everything the server needs. Each spawned task needs its own clone of the `Arc<H>` and of the token, moved into an `async move` block.

## Hint 2: One Loop, Three Things to Wait For
While the server runs, it waits for three things at once: the signal, a handler ending, and the next connection. That's one `tokio::select!` in a loop. The signal is a future you only get once, so pin it before the loop with `std::pin::pin!` and poll it as `&mut signal`; a future created inside the loop would start over on every pass.

## Hint 3: Collect Finished Handlers as You Go
A task that has ended stays in the `JoinSet` until you join it, and it still counts in `len()`. Joining handlers as they end, inside the loop, keeps `len()` equal to the number running, so it can serve as the limit:

```rust
Some(ended) = handlers.join_next() => { /* count it */ }
connection = connections.recv(), if handlers.len() < config.max_concurrent => { /* ... */ }
```

When the set is empty, `join_next` returns `None`, the pattern doesn't match, and `select!` keeps waiting on the other branches.

## Hint 4: One Token, Many Clones
Create one `CancellationToken` and give each handler a clone. Clones share their state, so `token.cancel()` on any of them cancels them all, including the clones of handlers that start afterwards.

## Hint 5: Closing the Door
Dropping the `Receiver` closes the channel: sending fails from then on, and the connections still waiting in it are dropped with it. Do it as soon as the loop ends, not when `serve` returns. Breaking out of the loop when `recv` returns `None` handles the other way shutdown starts, the channel closing.

## Hint 6: The Grace Period
After cancelling the token, race two things in a second loop: the next handler ending, and one `sleep(config.grace)` pinned before the loop. If `join_next` returns `None`, everything has ended and you're done. If the sleep wins, call `abort_all` and then join what's left. A handler that panicked comes back as an `Err` whose `is_panic()` is true, and an aborted one as an `Err` whose `is_cancelled()` is true.
