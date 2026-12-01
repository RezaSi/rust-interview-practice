/// A webhook event from a payment provider.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    PaymentSucceeded {
        payment_id: String,
        amount_cents: u64,
        currency: Currency,
    },
    PaymentFailed {
        payment_id: String,
        reason: String,
    },
    RefundIssued {
        refund_id: String,
        payment_id: String,
        amount_cents: u64,
    },
    /// An event type this client doesn't handle.
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Currency {
    Usd,
    Eur,
    Gbp,
}

/// A message a chat client sends to the server over a WebSocket.
#[derive(Debug, Clone, PartialEq)]
pub enum ClientMessage {
    Subscribe { channels: Vec<String> },
    Unsubscribe { channels: Vec<String> },
    Publish(String),
    Ping,
}

/// Where an application keeps its files.
#[derive(Debug, Clone, PartialEq)]
pub enum Storage {
    Memory,
    Disk { path: String },
    S3 { bucket: String, region: String },
}

/// The recipients of an email, which senders write either as one address or
/// as a list.
#[derive(Debug, Clone, PartialEq)]
pub enum Recipients {
    One(String),
    Many(Vec<String>),
}

impl Recipients {
    /// Every address, in order.
    pub fn to_vec(&self) -> Vec<String> {
        todo!("list the addresses in {self:?}")
    }
}

/// Parses one webhook event.
pub fn parse_event(json: &str) -> Result<Event, serde_json::Error> {
    todo!("parse an event from {} bytes of JSON", json.len())
}

/// Parses one client message.
pub fn parse_message(json: &str) -> Result<ClientMessage, serde_json::Error> {
    todo!("parse a message from {} bytes of JSON", json.len())
}

/// The compact JSON for `message`.
pub fn message_to_json(message: &ClientMessage) -> String {
    todo!("write {message:?} as JSON")
}

/// Parses a storage setting.
pub fn parse_storage(json: &str) -> Result<Storage, serde_json::Error> {
    todo!("parse a storage setting from {} bytes of JSON", json.len())
}

/// The compact JSON for `storage`.
pub fn storage_to_json(storage: &Storage) -> String {
    todo!("write {storage:?} as JSON")
}

/// Parses the recipients of an email.
pub fn parse_recipients(json: &str) -> Result<Recipients, serde_json::Error> {
    todo!("parse recipients from {} bytes of JSON", json.len())
}
