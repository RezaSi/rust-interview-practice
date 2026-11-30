use std::collections::HashMap;
use std::fmt;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Something that arrives in a client's inbox.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// A user connected after you did.
    Joined(String),
    /// A user disconnected.
    Left(String),
    /// A message someone sent to everyone.
    Broadcast { from: String, text: String },
    /// A message someone sent to you only.
    Private { from: String, text: String },
}

/// Everything that can go wrong in the chat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatError {
    EmptyUsername,
    UsernameTaken(String),
    RecipientNotFound(String),
}

impl fmt::Display for ChatError {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("describe {self:?}")
    }
}

impl std::error::Error for ChatError {}

/// The chat server. Cloning it gives another handle to the same server.
#[derive(Debug, Clone, Default)]
pub struct ChatServer {
    clients: Arc<Mutex<HashMap<String, Sender<Message>>>>,
}

impl ChatServer {
    /// Creates a server with nobody connected.
    pub fn new() -> Self {
        Self::default()
    }

    /// Connects a new user and returns their client.
    pub fn connect(&self, username: &str) -> Result<Client, ChatError> {
        todo!("connect {username:?} to {:?}", self.clients)
    }

    /// Returns the names of everyone connected, sorted.
    pub fn online_users(&self) -> Vec<String> {
        todo!("list the users in {:?}", self.clients)
    }
}

/// A connected user. Dropping the client disconnects it.
pub struct Client {
    username: String,
    inbox: Receiver<Message>,
    server: ChatServer,
}

impl Client {
    /// This client's username.
    pub fn username(&self) -> &str {
        &self.username
    }

    /// Sends `text` to every other connected user.
    pub fn broadcast(&self, text: &str) {
        todo!(
            "send {text:?} from {} through {:?}",
            self.username,
            self.server
        )
    }

    /// Sends `text` to one user.
    pub fn send_private(&self, to: &str, text: &str) -> Result<(), ChatError> {
        todo!("send {text:?} from {} to {to}", self.username)
    }

    /// Returns the next message if one is already waiting.
    pub fn try_receive(&self) -> Option<Message> {
        todo!("check {:?} for a waiting message", self.inbox)
    }

    /// Waits up to `timeout` for the next message.
    pub fn receive_timeout(&self, timeout: Duration) -> Option<Message> {
        todo!("wait up to {timeout:?} for a message")
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        // TODO: remove this client from the server and tell everyone else
        // that it left. (This one has no todo!(): a panic inside drop while
        // another panic is unwinding aborts the whole test run.)
    }
}
