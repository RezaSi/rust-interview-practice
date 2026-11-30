# Hints for Context Management

## Hint 1: A Tree of Shared Nodes
Make `Context` a thin wrapper around an `Arc<Node>`, and give every node an `Option<Arc<Node>>` pointing at its parent. A child then keeps its ancestors alive and can look things up along the chain, and cloning a context is cloning the `Arc`. Pointing from children to parents, never the other way, means there's no cycle and no need for `Weak`.

## Hint 2: What a Node Holds
- its parent;
- its deadline, worked out when it's created as the earlier of its own and its parent's;
- for nodes made by `with_cancel` and `with_timeout`, a `Mutex<Option<Instant>>` saying when it was canceled. The `CancelHandle` holds an `Arc` to the same node;
- for nodes made by `with_value`, a `Box<dyn Any + Send + Sync>`.

## Hint 3: Which Reason Came First
For `err`, collect the earliest cancel time anywhere up the chain, and check whether the deadline has passed. If both happened, the earlier one is the reason. Recording *when* a cancel happened, not only that it did, is what keeps the answer from changing later.

## Hint 4: Values by Type
`Box<dyn Any + Send + Sync>` can hold a value of any type that's `'static`, and `downcast_ref::<T>()` gives it back as `Some(&T)` only if it really is a `T`. Walk up the chain and return the first match; `Iterator::find_map` does exactly that.

## Hint 5: Waking Sleepers
Give every context in a tree a shared `Arc` to one `Mutex<()>` and one `Condvar`, created by `background` and passed on to every child.

- `cancel`: lock the mutex, record the time, `notify_all`.
- `sleep`: lock the mutex, then loop: if the context is done, return the reason; if the time is up, return `Ok`; otherwise `wait_timeout` until the deadline or the end of the sleep, whichever is sooner.

Because the check happens under the same lock that `cancel` takes, a cancel can't slip in between checking and waiting. Waking every sleeper in the tree for any cancel is fine: the ones it doesn't concern check, find nothing, and go back to sleep.

## Hint 6: Deadlines Don't Need a Timer
Nothing has to ring the bell when a deadline passes. A sleeper that waits with a timeout ending at the deadline wakes up on its own, and `err` sees the deadline has passed.

## Hint 7: Running a Task
Spawn a thread that runs the task, stores the outcome in an `Arc<Mutex<Option<...>>>`, and rings the bell. The caller waits like `sleep` does, but checks for the outcome first. `panic::catch_unwind(AssertUnwindSafe(task))` turns a panic in the task into `Err(payload)` instead of killing the thread silently, and `panic::resume_unwind(payload)` raises it again in the caller.

## Hint 8: Processing Items
Sleep first, then push. If the sleep returns an error, the item wasn't finished, so return `Interrupted` with what's in the vector so far.
