# Hints for Circuit Breaker Pattern

## Hint 1: One Struct for Everything That Changes
Put the state, the metrics, the time the circuit opened and the half-open trial counters in one private struct, and keep it in a `Mutex`. One lock means every decision sees a consistent picture.

## Hint 2: Lazy Timeouts
Nothing needs to wake up when the timeout passes. Whenever someone looks at the breaker (`call` or `state`), first check: is it open, and has `open_timeout` passed since it opened? If so, switch to half-open right then.

## Hint 3: Three Steps in `call`
1. Lock, decide whether the call may run (and update counters if it may), unlock.
2. Run the operation with no lock held.
3. Lock again and record the outcome.

If you run the operation while holding the lock, one slow call blocks every other caller, including `state()`.

## Hint 4: Stale Results
Between step 1 and step 3 another thread may have changed the state. Keep a counter that goes up on every state change (a *generation*). Remember its value in step 1; in step 3, only record the outcome if it's still the same.

## Hint 5: One Place for State Changes
Write a single helper that changes the state: it bumps the generation, records when the circuit opened, resets the trial counters or the metrics, and notes the `(from, to)` pair. Every rule then just calls it.

## Hint 6: Run the Hook After Unlocking
Collect the state changes in a `Vec` while you hold the lock, and call the hook after the guard is dropped. A hook that calls back into the breaker, for example to read the metrics, would otherwise deadlock.

## Hint 7: Generic Errors
`call` works with any error type `E`. You never need to look inside it: on `Err`, record a failure and hand the error back as `CallError::Inner(e)`. `result.map_err(CallError::Inner)` does that in one step.
