# Hints for Chat Server with Channels

## Hint 1: One Channel per Client
`std::sync::mpsc::channel()` returns a `(Sender<Message>, Receiver<Message>)` pair. The client keeps the `Receiver` as its inbox, and the server stores the `Sender` in its map under the username. Sending to a user means looking up their `Sender` and calling `send`.

## Hint 2: Shared Server State
Clients need to reach the server (to broadcast, and to remove themselves on drop), so the map lives in an `Arc<Mutex<...>>`. Cloning a `ChatServer` clones the `Arc`, not the map, which makes a server handle cheap to give to every client.

## Hint 3: Check and Insert Under One Lock
In `connect`, take the lock once, then check the name, notify the others and insert the new sender, all while holding it. If you lock, check, unlock and lock again to insert, two threads can connect the same name between your check and your insert.

## Hint 4: Who Gets Notified
Send `Joined(name)` to the users in the map *before* inserting the newcomer, and you won't notify the newcomer about itself. For broadcasts, skip the entry whose key is the sender's name.

## Hint 5: Receiving Without Blocking Forever
`Receiver` has `try_recv` (returns immediately) and `recv_timeout` (waits up to a limit). Both return a `Result`; turn it into an `Option` with `.ok()`.

## Hint 6: Disconnecting in `Drop`
`Drop::drop` runs automatically when a `Client` goes out of scope or is passed to `drop()`. In it, lock the server, remove your own entry, then send `Left(your name)` to everyone left in the map. Don't `unwrap` the lock there: a panic inside `drop` while another panic is already unwinding aborts the program. `lock().unwrap_or_else(PoisonError::into_inner)` keeps going even if the mutex is poisoned.

## Hint 7: Sending Can Fail, Here It Shouldn't
`Sender::send` returns an error when the receiver is gone. Because a client removes its sender from the map in `drop`, before its receiver is dropped, sends to entries still in the map always succeed. Ignoring the result with `let _ = sender.send(...)` is fine here; leave a comment saying why.
