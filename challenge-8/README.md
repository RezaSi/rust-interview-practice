[View the Scoreboard](SCOREBOARD.md)

# Challenge 8: Chat Server with Channels

## Problem Statement

Implement an in-memory chat server. Users connect with a unique name, receive messages through their own inbox, broadcast to everyone, send private messages, and disconnect.

Each connected user owns a `Client` with the receiving end of a channel. The server keeps the sending ends. This version leans on ownership more than the Go one does:

- **Disconnecting is dropping the client.** `Client` implements `Drop`, so a disconnected client can't be used by accident; the compiler won't let you touch it after it's gone.
- **You send *as* a client.** `broadcast` and `send_private` are methods on `Client`, so nobody can send in someone else's name, and the "sender is disconnected" error from the Go version can't happen.
- **Messages are data, not formatted strings.** An inbox receives `Message` values you can `match` on.

## Types and Function Signatures

```rust
pub enum Message {
    Joined(String),                            // a user connected after you did
    Left(String),                              // a user disconnected
    Broadcast { from: String, text: String },
    Private { from: String, text: String },
}

pub enum ChatError {
    EmptyUsername,
    UsernameTaken(String),
    RecipientNotFound(String),
}

#[derive(Clone)]
pub struct ChatServer { /* Arc<Mutex<HashMap<String, Sender<Message>>>> */ }

impl ChatServer {
    pub fn new() -> Self                                          // provided
    pub fn connect(&self, username: &str) -> Result<Client, ChatError>
    pub fn online_users(&self) -> Vec<String>
}

pub struct Client { /* username, inbox: Receiver<Message>, server handle */ }

impl Client {
    pub fn username(&self) -> &str                                // provided
    pub fn broadcast(&self, text: &str)
    pub fn send_private(&self, to: &str, text: &str) -> Result<(), ChatError>
    pub fn try_receive(&self) -> Option<Message>
    pub fn receive_timeout(&self, timeout: Duration) -> Option<Message>
}

impl Drop for Client { /* disconnects */ }
```

## Requirements

1. **Connecting:** `connect` fails with `EmptyUsername` for `""` and with `UsernameTaken(name)` if that exact name is connected (names are case-sensitive). On success, every user who was already connected receives `Joined(name)`. The new user doesn't receive anything about the users who were there before.
2. **Broadcast:** delivers `Broadcast { from, text }` to every connected user except the sender.
3. **Private messages:** `send_private` delivers `Private { from, text }` to one user, or fails with `RecipientNotFound(name)` if nobody by that name is connected.
4. **Disconnecting:** dropping a `Client` removes it from the server and sends `Left(name)` to everyone still connected. The name can then be used again.
5. **Order:** a user receives one sender's messages in the order they were sent.
6. **Receiving:** `try_receive` returns a waiting message or `None` immediately; `receive_timeout` waits up to the timeout and returns `None` if nothing arrived.
7. **Concurrency:** clients can be moved to other threads and used at the same time, and the server must handle at least 100 clients. A `ChatServer` is a cheap handle: clones share the same chat.
8. **Errors** implement `std::error::Error`, with these messages:
   - `EmptyUsername`: `username must not be empty`
   - `UsernameTaken("alice")`: `username alice is already taken`
   - `RecipientNotFound("zoe")`: `no user called zoe is connected`

## Example

```rust
let server = ChatServer::new();
let alice = server.connect("alice")?;
let bob = server.connect("bob")?;

alice.try_receive();               // Some(Joined("bob"))

alice.broadcast("Hello everyone!");
bob.try_receive();                 // Some(Broadcast { from: "alice", text: "Hello everyone!" })

bob.send_private("alice", "hi")?;
alice.try_receive();               // Some(Private { from: "bob", text: "hi" })

drop(bob);
alice.try_receive();               // Some(Left("bob"))
server.online_users();             // ["alice"]
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 8` from the repository root. It copies the starter code to `challenge-8/submissions/<your-username>/solution.rs`.
- **Implement** everything marked with `todo!()`, and the `Drop` implementation.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-8/submissions/<your-username>
cargo test
```

Or from the `challenge-8/` directory:

```bash
./run_tests.sh <your-username>
```
