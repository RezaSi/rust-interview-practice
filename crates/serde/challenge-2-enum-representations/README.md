[View the Scoreboard](SCOREBOARD.md)

# Serde Challenge 2: Enum Representations

A Rust enum is one of its variants at a time, and JSON has several common ways to say which one: a key named after the variant, a `"type"` field next to the data, a tag field and a content field side by side, or no tag at all and a shape that gives it away. Serde supports all four, and real formats use all four. In this challenge you'll read and write one of each: webhook events from a payment provider, the messages of a chat protocol, a storage setting and the recipients of an email.

## Challenge Requirements

The types are in the starter code. Add the derives and serde attributes they need, and implement the functions.

- **Webhook events** carry a `"type"` field next to the event's own fields, which are camelCase. The `"type"` field can come anywhere in the object.
  - `"payment.succeeded"` has `paymentId`, `amountCents` and `currency`, a capitalized code: `"USD"`, `"EUR"` or `"GBP"`.
  - `"payment.failed"` has `paymentId` and `reason`.
  - `"refund.issued"` has `refundId`, `paymentId` and `amountCents`.
  - Any other type becomes `Event::Unknown`, so the client keeps working when the provider adds event types. A missing `"type"`, or a known event missing one of its fields, is an error.
  - Events are only ever read, never written.
- **Client messages** put the operation in `"op"` and its arguments in `"data"`, in either order. Operations are snake_case. `Ping` has no arguments and is written without a `"data"` key.
- **Storage settings** use serde's default representation: the backend's name as the only key, around the backend's settings, or just the name for a backend without settings. Names are lowercase.
- **Recipients** are either a single address or a list of addresses, with no tag; the shape tells which. `to_vec` lists the addresses either way.

## Types and Function Signatures

```rust
pub enum Event {
    PaymentSucceeded { payment_id: String, amount_cents: u64, currency: Currency },
    PaymentFailed { payment_id: String, reason: String },
    RefundIssued { refund_id: String, payment_id: String, amount_cents: u64 },
    Unknown,
}

pub enum Currency { Usd, Eur, Gbp }

pub enum ClientMessage {
    Subscribe { channels: Vec<String> },
    Unsubscribe { channels: Vec<String> },
    Publish(String),
    Ping,
}

pub enum Storage {
    Memory,
    Disk { path: String },
    S3 { bucket: String, region: String },
}

pub enum Recipients {
    One(String),
    Many(Vec<String>),
}

impl Recipients {
    pub fn to_vec(&self) -> Vec<String>;
}

pub fn parse_event(json: &str) -> Result<Event, serde_json::Error>;
pub fn parse_message(json: &str) -> Result<ClientMessage, serde_json::Error>;
pub fn message_to_json(message: &ClientMessage) -> String;
pub fn parse_storage(json: &str) -> Result<Storage, serde_json::Error>;
pub fn storage_to_json(storage: &Storage) -> String;
pub fn parse_recipients(json: &str) -> Result<Recipients, serde_json::Error>;
```

## Examples

Webhook events:

```json
{"type": "payment.succeeded", "paymentId": "pay_1", "amountCents": 1999, "currency": "EUR"}
{"type": "payment.failed", "paymentId": "pay_2", "reason": "card_declined"}
{"type": "refund.issued", "refundId": "re_1", "paymentId": "pay_1", "amountCents": 500}
{"type": "dispute.created", "disputeId": "dp_1"}
```

The last one is `Event::Unknown`.

Client messages:

```json
{"op": "subscribe", "data": {"channels": ["general", "random"]}}
{"op": "unsubscribe", "data": {"channels": ["random"]}}
{"op": "publish", "data": "hello"}
{"op": "ping"}
```

Storage settings:

```json
"memory"
{"disk": {"path": "/var/lib/app"}}
{"s3": {"bucket": "uploads", "region": "eu-west-1"}}
```

Recipients:

```json
"ada@example.com"
["ada@example.com", "grace@example.com"]
```

## Testing Requirements

Your solution must pass tests for:

- reading every event type, with the `"type"` field anywhere in the object
- unknown event types becoming `Event::Unknown`, and a missing type or a missing field being an error
- currency codes in capitals
- writing messages with `"op"` and `"data"`, and `Ping` without data
- reading messages whose `"data"` comes before `"op"`, messages surviving a round trip, and rejecting an unknown operation
- writing and reading each storage backend, and rejecting anything but exactly one backend
- reading one recipient or a list, rejecting other shapes, and listing the addresses

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh crates/serde/challenge-2-enum-representations` from the repository root. It copies the starter code to `crates/serde/challenge-2-enum-representations/submissions/<your-username>/solution.rs`.
- **Add** the derives and attributes, and implement the functions.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd crates/serde/challenge-2-enum-representations/submissions/<your-username>
cargo test
```

Or from the challenge's directory:

```bash
./run_tests.sh <your-username>
```

The first build compiles serde and serde_json, which takes a little while. Later runs only recompile your code.
