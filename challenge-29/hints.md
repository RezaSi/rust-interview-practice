# Hints for Rate Limiter

## Hint 1: One Lock Around the Changing Parts
Settings like the rate and the burst never change, and the clock handles its own locking, so they can be plain fields. Everything that does change (permits, counters, the log of grants, the metrics) goes in one struct inside a `Mutex`. Hold the lock for the whole check-and-take, so that two threads can't both see the last permit and both take it.

## Hint 2: Refill When Asked
The token bucket doesn't need a background thread adding permits. Whenever it's used, work out how much time has passed since it was last updated, add that many permits, cap them at the burst, and remember the time.

## Hint 3: Count in Whole Numbers
Floating-point permits drift: adding 0.1 ten times gives 0.9999999999999999. Count in "nanopermits" instead, a billion to the permit. `rate` permits per second is then exactly `rate` nanopermits per nanosecond, so refilling is `elapsed.as_nanos() * rate`, with no rounding at all. Use `u128` and overflow isn't a concern either.

## Hint 4: How Long Until the Bucket Has Enough
Missing nanopermits divided by `rate` is the wait in nanoseconds. Round up with `div_ceil`, or the wait ends a nanosecond too early.

## Hint 5: Which Window Is It?
The index of the current fixed window is the time since the limiter was created divided by the window length, both in nanoseconds. When the index changes, start counting from zero. The next window starts at `(index + 1) * window` after creation.

## Hint 6: A Log of Grants
For the sliding window, keep a `VecDeque<Instant>` with one entry per granted permit, oldest first. Before each decision, pop everything from the front that has stopped counting (`t + window <= now`). The log then never holds more than `limit` entries. If there are `free` slots and `n` are wanted, the oldest `n - free` entries have to expire first, and the last of those is `log[n - free - 1]`.

## Hint 7: Writing `wait_n` Once
`wait_n` only needs the other trait methods. In a loop: ask `time_until(n)`. `None` means `ExceedsBurst`. Zero means try `allow_n(n)`; if another thread got there first, go around again. Anything else is a wait: add it to the total, give up with `Timeout` if the total is over `timeout`, and otherwise sleep for it on `self.clock()`.

## Hint 8: Keep `time_until` and `allow_n` in Agreement
If `time_until` says zero but `allow_n` refuses, `wait_n` goes around its loop forever. Make both use the same rules, for example the same `<=` when deciding which permits have stopped counting.

## Hint 9: Configuration
`from_str` is a `match` on the string, with `ConfigError::UnknownAlgorithm(name.to_string())` for anything else. In `new_limiter`, match guards keep the checks flat: `Algorithm::TokenBucket if config.burst == 0 => Err(ConfigError::ZeroBurst)`. Each limiter goes in a `Box` to become a `Box<dyn RateLimiter>`.
