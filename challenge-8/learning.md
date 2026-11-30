# Learning Materials for Chat Server with Channels

## Channels in the Standard Library

`std::sync::mpsc` stands for *multiple producer, single consumer*. A channel has a cloneable sending half and one receiving half:

```rust
use std::sync::mpsc;
use std::thread;

let (tx, rx) = mpsc::channel();
for id in 0..3 {
    let tx = tx.clone();
    thread::spawn(move || tx.send(format!("hello from {id}")).unwrap());
}
drop(tx); // drop the original sender, or the loop below never ends

for message in rx {
    println!("{message}");
}
```

There's no `close()`. A channel is closed when every `Sender` has been dropped: after that, `recv` returns an error and iterating over the receiver ends. Sending to a channel whose `Receiver` is gone also returns an error, instead of panicking.

Ways to receive:

| Method | Behavior |
|--------|----------|
| `recv()` | blocks until a message arrives or the channel closes |
| `try_recv()` | returns immediately, with an error if nothing is waiting |
| `recv_timeout(d)` | blocks at most `d` |
| `iter()` / `for m in rx` | blocks for each message, stops when the channel closes |

Each sender's messages arrive in the order they were sent.

## Bounded and Unbounded

`mpsc::channel()` is unbounded: `send` never blocks, and messages queue up in memory if the receiver falls behind. `mpsc::sync_channel(n)` holds at most `n` messages and makes `send` block when it's full. That's *backpressure*, and it matters for chat: one user who never reads their inbox shouldn't grow the server's memory forever. The usual answer is a bounded channel with `try_send`, dropping messages (or the slow client) when it's full.

This challenge uses unbounded channels. Because `send` never blocks, holding the server lock while sending is fine. With bounded channels, blocking on a full inbox while holding the lock would stall every other user.

## Shared State: `Arc<Mutex<...>>`

The server state is a map from username to that user's `Sender`. Every client needs access to it, from whatever thread the client lives on:

```rust
#[derive(Clone, Default)]
pub struct ChatServer {
    clients: Arc<Mutex<HashMap<String, Sender<Message>>>>,
}
```

`Arc` (atomically reference-counted) gives shared ownership across threads; `Mutex` makes mutation safe. Wrapping the `Arc` in a struct that derives `Clone` is a common pattern: cloning the handle is cheap and every clone talks to the same server.

## RAII: Disconnecting in `Drop`

A type that implements `Drop` runs code when its value goes out of scope:

```rust
impl Drop for Client {
    fn drop(&mut self) {
        // remove self from the server, tell everyone
    }
}

{
    let bob = server.connect("bob")?;
    bob.broadcast("hi");
} // bob is dropped here and disconnects
```

This pattern is called RAII (resource acquisition is initialization). `MutexGuard` unlocking, `File` closing and `JoinHandle` detaching all work the same way. For the chat server it means there's no "disconnected client" state to worry about: once a client is disconnected, it no longer exists.

Two cautions:

- Fields are dropped *after* `drop` returns, in declaration order. That's why the server's sender can be removed from the map before the client's receiver goes away.
- Don't panic inside `drop`. If a value is dropped while the thread is already unwinding from another panic, a second panic aborts the whole process.

## `Send` and `Sync` for the Client

`Receiver<T>` is `Send` but not `Sync`: you can move it to another thread, but two threads can't share one. So `Client` is `Send` and not `Sync`. A client can live on any thread, but only one thread uses it at a time. The compiler enforces that; try sharing `&client` between two spawned threads and see what it says.

## Messages as an Enum

The Go version delivers formatted strings like `"[alice]: hi"`. An enum keeps the structure:

```rust
match client.receive_timeout(Duration::from_secs(1)) {
    Some(Message::Private { from, text }) => println!("{from} whispers: {text}"),
    Some(Message::Broadcast { from, text }) => println!("{from}: {text}"),
    Some(Message::Joined(name)) => println!("{name} joined"),
    Some(Message::Left(name)) => println!("{name} left"),
    None => {}
}
```

Formatting happens at the edge, when a message is shown to a person, not in the middle of the system.

## In Real Projects

- [crossbeam-channel](https://docs.rs/crossbeam-channel) offers multi-producer multi-consumer channels and a `select!` macro. (The standard library's `mpsc` has been built on a port of its implementation since Rust 1.67.)
- In async code, `tokio::sync` has `mpsc`, `broadcast` (every receiver gets every message, a natural fit for chat rooms), `oneshot` and `watch` channels. The tokio crate track covers them.

## Coming from Go

If you solved this challenge in the Go track:

- **Closing:** Go channels are closed explicitly, and sending on a closed channel panics, a classic bug in chat servers when a client disconnects mid-broadcast. Rust channels close when the last sender is dropped, and sending to a channel nobody listens to returns an error.
- **Disconnected clients:** after Go's `Disconnect(client)`, the `*Client` still exists and its methods can still be called. Here disconnecting *is* dropping, so using a client afterwards doesn't compile.
- **Direction:** Go channels are many-to-many by default. `std::sync::mpsc` has many senders and one receiver, which matches the design: each inbox has one owner.
- **select:** Go's `select` waits on several channels. std's `mpsc` has no equivalent; use `crossbeam_channel::select!` or `tokio::select!`.
- **Shared maps:** in Go, the client map plus a `sync.Mutex` next to it; in Rust, `Mutex<HashMap<..>>`, where the map can't be reached without the lock.

## Further Reading

- [The Rust Book: Using Message Passing to Transfer Data Between Threads](https://doc.rust-lang.org/book/ch16-02-message-passing.html)
- [`std::sync::mpsc`](https://doc.rust-lang.org/std/sync/mpsc/index.html)
- [The Rust Book: Running Code on Cleanup with the `Drop` Trait](https://doc.rust-lang.org/book/ch15-03-drop.html)
- [`std::sync::Arc`](https://doc.rust-lang.org/std/sync/struct.Arc.html)
- [Rust Atomics and Locks, chapter 5: Building Our Own Channels](https://marabos.nl/atomics/building-channels.html)
