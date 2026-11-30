[View the Scoreboard](SCOREBOARD.md)

# Challenge 30: Context Management

## Problem Statement

Go's `context` package carries three things through a call tree: a cancellation signal, a deadline and request-scoped values. Practically every Go server uses it. Rust's standard library has nothing like it. Async code uses cancellation tokens and timeouts from crates like Tokio instead, and passes values along explicitly. Building a small `Context` yourself is a good way to see how those pieces work underneath: shared ownership with `Arc`, waiting with a `Condvar`, and looking values up by type with `Any`.

Your `Context` supports:

1. **Cancellation:** `with_cancel` creates a child context and a `CancelHandle`. Cancelling a context cancels everything derived from it, but never its parent.
2. **Deadlines:** `with_timeout` creates a child that's done once its deadline passes. A child can't outlive its parent's deadline.
3. **Values:** `with_value` creates a child that carries a value, and `value::<T>()` finds the nearest value of type `T`.
4. **Waiting:** `sleep` waits for a while but returns early once the context is done, and `run` runs a task on another thread and stops waiting for it once the context is done.

On top of it, `process_items` works through a list and stops between items when the context is done.

## Types and Function Signatures

```rust
pub enum ContextError {
    Canceled,
    DeadlineExceeded,
}

pub struct Interrupted {
    pub processed: Vec<String>,
    pub reason: ContextError,
}

impl Context {
    pub fn background() -> Context
    pub fn with_cancel(&self) -> (Context, CancelHandle)
    pub fn with_timeout(&self, timeout: Duration) -> (Context, CancelHandle)
    pub fn with_value<T: Any + Send + Sync>(&self, value: T) -> Context
    pub fn value<T: Any>(&self) -> Option<&T>
    pub fn deadline(&self) -> Option<Instant>
    pub fn err(&self) -> Option<ContextError>
    pub fn is_done(&self) -> bool
    pub fn sleep(&self, duration: Duration) -> Result<(), ContextError>
    pub fn run<T: Send + 'static>(&self, task: impl FnOnce() -> T + Send + 'static) -> Result<T, ContextError>
}

impl CancelHandle {
    pub fn cancel(&self)
}

pub fn process_items(ctx: &Context, items: &[&str], per_item: Duration) -> Result<Vec<String>, Interrupted>
```

`ContextError`, `Interrupted` and `is_done` are provided. `Context` and `CancelHandle` start with a placeholder field, `_todo`; replace it with the fields your design needs.

## Behavior

- **`background()`** is the root: never done, no deadline, no values.
- **Clones** of a context share everything, so a cancel shows up in every clone.
- **`cancel`** makes the handle's context, and every context derived from it, done with `Canceled`. Calling it twice changes nothing, and dropping a handle without calling it cancels nothing.
- **`with_timeout(timeout)`** gives the child a deadline `timeout` from now, or its parent's deadline if that's sooner. `deadline()` reports the earliest deadline along the chain, so children made with `with_cancel` or `with_value` report their parent's.
- **`err()`** is `None` until the context is done, and then the reason. Whichever happened first is the reason, and it never changes afterwards: a deadline that passed isn't turned into `Canceled` by a later cancel, nor the other way around.
- **`value::<T>()`** returns the value of type `T` from the nearest context that has one: the context itself first, then its parent, and so on up. Values are told apart by type, so wrap them in types of your own (`struct UserId(u64)`).
- **`sleep(duration)`** returns `Ok(())` once `duration` has passed, or the reason as soon as the context is done, whichever comes first. On a context that's already done, it returns immediately. A cancel from another thread wakes sleepers straight away, including sleepers on contexts derived from the canceled one.
- **`run(task)`** runs `task` on a new thread and returns `Ok` with its result, or the reason as soon as the context is done. In that case the task keeps running, because nothing can stop a thread from the outside. On a context that's already done, the task doesn't start at all. If the task panics, `run` panics with the same payload.
- **`process_items`** goes through the items in order: for each one it sleeps `per_item` on the context, then adds `"processed_<item>"` to the results. Once the context is done, it returns `Interrupted` with the results so far; the item whose sleep was interrupted doesn't count.

## Requirements

1. `Context` is `Clone + Send + Sync` and `CancelHandle` is `Send`: the tests use both from several threads.
2. Don't poll in a loop with short sleeps. Waiters block on a `Condvar`, or something like it, and get woken when a context is canceled.
3. The tests run in real time with generous margins, and any wait that's still going after 5 seconds fails its test.

## Sample Input and Output

### Sample Input 1

```
let root = Context::background();
let (parent, cancel) = root.with_cancel();
let child = parent.with_value(42_u32);
cancel.cancel();
child.err()
root.err()
child.value::<u32>()
```

### Sample Output 1

```
Some(Canceled)
None
Some(42)
```

### Sample Input 2

```
let (ctx, _cancel) = Context::background().with_timeout(Duration::from_millis(50));
ctx.sleep(Duration::from_secs(10))
```

### Sample Output 2

```
Err(DeadlineExceeded)
```

It returns after about 50 ms, not 10 seconds.

### Sample Input 3

```
Context::background().run(|| 6 * 7)
```

### Sample Output 3

```
Ok(42)
```

### Sample Input 4

```
process_items(&Context::background(), &["a", "b"], Duration::from_millis(1))
```

### Sample Output 4

```
Ok(["processed_a", "processed_b"])
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 30` from the repository root. It copies the starter code to `challenge-30/submissions/<your-username>/solution.rs`.
- **Implement** `Context`, `CancelHandle` and `process_items`.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-30/submissions/<your-username>
cargo test
```

Or from the `challenge-30/` directory:

```bash
./run_tests.sh <your-username>
```
