# Learning Materials for Channels

## Sharing State by Passing Messages

When several tasks need the same data, there are two ways to arrange it. One is to share it behind a lock, so every task can reach in. The other is to give the data to a single task and have everyone else send that task messages. The second is called an actor, and in async code it often works out better:

- Only one task ever touches the data, so there's no lock to forget and no lock held across an `.await`.
- The task that owns the data can do async work, such as writing to a database, between messages without blocking anyone who's waiting on a lock.
- All the logic for the data lives in one loop, which makes it easy to read and to test.

The cost is a message and a reply for every operation, which is small next to most I/O.

## mpsc: Many Senders, One Receiver

```rust
use tokio::sync::mpsc;

let (tx, mut rx) = mpsc::channel::<String>(32);

let tx2 = tx.clone();
tokio::spawn(async move {
    tx2.send("from a task".to_string()).await.unwrap();
});
tx.send("from here".to_string()).await.unwrap();
drop(tx);

while let Some(message) = rx.recv().await {
    println!("{message}");
}
```

The loop ends once every `Sender` has been dropped and the messages already sent have been read. That's the only way a channel closes: there's no `close` for senders to call.

`mpsc::channel(32)` is bounded. Once 32 messages are waiting, `send` waits for the receiver to take one. That's backpressure: a fast producer slows down to the speed of its consumer instead of filling memory. `mpsc::unbounded_channel()` never makes senders wait, and nothing stops it from growing. A capacity of 0 panics.

`send` fails, and gives the message back inside the error, when the receiver has been dropped.

## oneshot: One Value, Once

```rust
use tokio::sync::oneshot;

let (reply_tx, reply_rx) = oneshot::channel();
tokio::spawn(async move {
    let _ = reply_tx.send(expensive_lookup().await);
});
let answer = reply_rx.await?; // Err if the sender was dropped without sending
```

`send` takes the sender by value, so it can only be called once, and it isn't async because there's always room for the one value. A request that carries a `oneshot::Sender` is how you get an answer back from another task.

## Actors

An actor is a task that owns some state and a receiver, plus a handle type that hides the channel from the rest of the program. Here's one that hands out unique ids:

```rust
enum Request {
    NextId { reply: oneshot::Sender<u64> },
}

#[derive(Clone)]
pub struct IdAllocator {
    requests: mpsc::Sender<Request>,
}

impl IdAllocator {
    pub fn spawn() -> Self {
        let (requests, mut inbox) = mpsc::channel(16);
        tokio::spawn(async move {
            let mut next = 1;
            while let Some(Request::NextId { reply }) = inbox.recv().await {
                let _ = reply.send(next);
                next += 1;
            }
        });
        Self { requests }
    }

    pub async fn next_id(&self) -> u64 {
        let (reply, answer) = oneshot::channel();
        self.requests
            .send(Request::NextId { reply })
            .await
            .expect("the allocator stopped");
        answer.await.expect("the allocator stopped")
    }
}
```

The actor runs until `recv` returns `None`, which is when the last handle, and with it the last sender, is dropped. So an actor stops on its own once nobody can talk to it, unless something keeps a sender alive: a copy stored inside the actor's own task, or a handle parked in a struct that lives forever. When an actor never stops, look for that sender.

## Several Workers, One Queue

A Tokio `mpsc::Receiver` has one owner and can't be cloned. When several workers need to take jobs from the same queue, the usual options are:

- Share the receiver as `Arc<tokio::sync::Mutex<Receiver<T>>>`, and lock it only to take the next job.
- Use a channel built for several receivers, such as the [`async-channel`](https://docs.rs/async-channel) crate, whose receivers can be cloned.
- Give each worker a channel of its own and hand out jobs in turn. That's simple, but one slow job holds up everything queued behind it on that worker.

The mutex there has to be Tokio's. Locking it is async, and its guard can be held across an `.await`, which you need while waiting in `recv`. A `std::sync::Mutex` guard can't be held across an `.await` inside `tokio::spawn`: it isn't `Send`, so the compiler rejects the task. For short critical sections with no `.await` inside, the std mutex is the better choice, and the [Shared state](https://tokio.rs/tokio/tutorial/shared-state) chapter of the Tokio tutorial explains why.

## Backpressure Can Deadlock

A bounded channel makes its sender wait when it's full. That's what you want from a queue, but it means two tasks can end up waiting on each other forever: A waits for room in a channel only B empties, while B waits for room in a channel only A empties. Neither ever wakes up, and nothing reports an error.

Pipelines avoid it by letting data flow one way and making sure every channel has a reader that isn't blocked on something downstream. For a pool of workers, that means the task that feeds the jobs and the task that collects the results shouldn't be the same task, unless the result channel can hold every result.

## Putting Results Back in Order

Workers finish in whatever order they finish. To return results in input order, number each job on the way in, send the number along with the result, and put each result in its place:

```rust
let mut results = vec![0; count];
while let Some((index, value)) = results_rx.recv().await {
    results[index] = value;
}
```

## broadcast: Every Receiver Sees Every Message

```rust
use tokio::sync::broadcast;

let (tx, mut first) = broadcast::channel(16);
let mut second = tx.subscribe();

assert_eq!(tx.send("hello").unwrap(), 2); // two receivers got it
assert_eq!(first.recv().await.unwrap(), "hello");
assert_eq!(second.recv().await.unwrap(), "hello");
```

The channel keeps the last `capacity` values in one buffer shared by every receiver, and each receiver has its own position in it. A few things work differently from `mpsc`:

- A slow receiver doesn't make the sender wait. When the buffer is full, the oldest value is overwritten. A receiver that hadn't read it gets `Err(RecvError::Lagged(n))` from its next `recv`, with how many values it missed, and the `recv` after that continues from the oldest value still kept.
- Tokio rounds the capacity up to the next power of two, so `broadcast::channel(3)` keeps 4 values.
- Each receiver gets its own clone of every value, so `T` must be `Clone`. For large values, send an `Arc<T>`.
- A receiver only gets values sent after it subscribed.
- `send` fails when there are no receivers at all, which for an event stream usually just means nobody's listening.
- After the last sender is dropped, receivers still get the values already sent, then `Err(RecvError::Closed)`.

## Choosing a Channel

| Channel | Who sends and receives | When a receiver falls behind | Typical use |
|---------|------------------------|------------------------------|-------------|
| `mpsc` | many senders, one receiver | senders wait | work queues, messages to an actor |
| `oneshot` | one sender, one receiver, one value | can't happen | the reply to a request |
| `broadcast` | many senders, many receivers, each gets every value | the oldest values are dropped and the receiver is told | events, notifications |
| `watch` | many senders, many receivers, only the latest value | older values are replaced | configuration, status, shutdown signals |

## Coming from Go

The same three pieces written in Go, and what changes:

- **Buffered channels.** `make(chan T, n)` is `mpsc::channel(n)`. Go's unbuffered channel, where every send waits for a receiver, has no Tokio equivalent; `mpsc::channel(1)` is the closest.
- **Receivers.** Any number of goroutines can receive from the same Go channel, which is how a Go worker pool usually takes its jobs: every worker runs `for job := range jobs`. A Tokio mpsc channel has exactly one receiver, so the workers share it through a mutex or you use a crate like `async-channel`.
- **Closing.** In Go, the sender calls `close(jobs)` when it's done, and mistakes are runtime failures: closing twice or sending on a closed channel panics, and never closing leaves a `range` loop waiting forever. In Rust the channel closes when the last `Sender` is dropped, so ownership does it for you. The mistake that's left is keeping a sender alive by accident, which shows up as a loop that never ends.
- **Waiting for workers.** A Go pool often starts one more goroutine that calls `wg.Wait()` and then `close(results)`. In Rust, each worker owns a clone of the result sender, and dropping your own copy plays the part of that goroutine: the channel closes when the last worker is done.
- **Replies.** A `reply chan T` field in a request struct becomes a `oneshot::Sender<T>`. Because `send` consumes the sender, replying twice doesn't compile.
- **Broadcasting.** Go has no broadcast channel. Fanning out to subscribers is usually a slice of channels and a loop, plus a decision about a slow subscriber: block everyone, drop the event, or buffer without limit. Tokio's `broadcast` makes that decision for you: drop the oldest and tell the slow receiver what it missed.
- **`select`.** Waiting on several channels at once is `tokio::select!`, which the next challenge covers.

## Further Reading

- [The Tokio tutorial: Channels](https://tokio.rs/tokio/tutorial/channels)
- [Actors with Tokio](https://ryhl.io/blog/actors-with-tokio/), Alice Ryhl
- [`tokio::sync`](https://docs.rs/tokio/latest/tokio/sync/index.html), an overview of Tokio's channels and locks
- [`tokio::sync::broadcast`](https://docs.rs/tokio/latest/tokio/sync/broadcast/index.html)
- [`tokio::sync::mpsc`](https://docs.rs/tokio/latest/tokio/sync/mpsc/index.html)
