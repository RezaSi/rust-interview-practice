# Hints for Channels

## Hint 1: One Message Type for the Actor
Give the actor an enum with one variant per thing a handle can ask for, such as `Increment { key, by }`, `Get { key }` and `Snapshot`. The handle holds the `mpsc::Sender` for that enum, and the actor's task owns the `Receiver` and the map. `#[derive(Clone)]` on the handle then just clones the sender, and every clone reaches the same actor.

## Hint 2: Getting an Answer Back
A message can carry its own reply channel. Put a `oneshot::Sender<u64>` in the `Get` variant: the handle creates the oneshot pair, sends the message with the sender inside, then awaits the receiver. The actor answers with `reply.send(count)`. If the asking task has gone away in the meantime, that `send` fails, and the actor can ignore it.

## Hint 3: When the Actor Stops
`while let Some(command) = receiver.recv().await` ends when `recv` returns `None`, which happens once every `Sender` is gone. If the actor never stops, look for a sender that's still alive: one the actor's task holds itself, or one kept somewhere besides the handles.

## Hint 4: Many Workers, One Receiver
A Tokio `mpsc::Receiver` can't be cloned, so the workers can't each have one. Share it as `Arc<tokio::sync::Mutex<Receiver<_>>>`, and hold the lock only while taking the next item:

```rust
let next = receiver.lock().await.recv().await;
```

The guard is dropped at the end of that statement, so the other workers can take items while this one processes its own. Holding it while processing would let only one worker run at a time.

## Hint 5: Feeding the Work and Collecting the Results
The work channel holds only `workers` items, so `send` waits whenever every worker is busy. If the task that sends the items is also the one that collects the results, it can be stuck sending while the workers are stuck waiting for someone to collect a result. Send the items from a task of their own, numbered with `enumerate` on the way in so each result can go back to its place.

The loop that collects results ends when the result channel closes, which is when every result sender has been dropped. Each worker drops its clone when it finishes, but the sender you cloned them from stays alive until you drop it yourself.

## Hint 6: The Topic Is a Broadcast Channel
`tokio::sync::broadcast::channel(capacity)` returns a `Sender` and a first `Receiver`. Keep the sender in the topic; the first receiver can be dropped, since `sender.subscribe()` makes a new one for each subscriber. `sender.send(event)` returns how many receivers got the event, or an error when there are none. `recv()` fails with `RecvError::Lagged(n)` for a receiver that fell behind and with `RecvError::Closed` once the senders are gone and everything has been read.
