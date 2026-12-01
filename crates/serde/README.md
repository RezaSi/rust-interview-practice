# Serde Challenges

Serde is how Rust programs read and write JSON, TOML, YAML and most other data formats. You describe your data as ordinary structs and enums, derive two traits, and a format crate such as serde_json does the reading and writing. These four challenges go from that first derive to the messy data production systems actually send: renamed fields, events of many kinds, custom value formats, broken lines and payloads that must not change.

Every challenge uses JSON through serde_json, but the attributes and traits work the same with any format serde supports.

## Challenge Overview

### [Challenge 1: Derive Basics](./challenge-1-derive-basics/)
**Difficulty:** Beginner | **Time:** 30-45 min

Map a user record from an API and an editor's settings file to Rust types, and read single values out of JSON of any shape.

**Topics:** `#[derive(Serialize, Deserialize)]`, `rename_all`, `default`, `skip_serializing_if`, `deny_unknown_fields`, error positions, `serde_json::Value`, JSON Pointer

### [Challenge 2: Enum Representations](./challenge-2-enum-representations/)
**Difficulty:** Intermediate | **Time:** 45-60 min

Read payment webhooks tagged with a `"type"` field, write the messages of a chat protocol, and handle a storage setting and an email's recipients: one enum in each of serde's four representations.

**Topics:** externally, internally and adjacently tagged enums, untagged enums, `rename_all_fields`, `#[serde(other)]`

### [Challenge 3: Custom Formats](./challenge-3-custom-formats/)
**Difficulty:** Advanced | **Time:** 60-90 min

Write durations as `1h30m`, accept only valid email addresses, store bytes as hex, and read a color written either as `"#ff8800"` or as `[255, 136, 0]`.

**Topics:** `#[serde(with = "...")]`, `try_from` and `into`, hand-written `Serialize` and `Deserialize`, `Visitor`, serde's error constructors

### [Challenge 4: Real-World Payloads](./challenge-4-real-world-payloads/)
**Difficulty:** Advanced | **Time:** 60-90 min

Read a log export with undeclared keys, renamed fields and broken lines, borrow strings from the input instead of copying them, and pass webhook payloads through byte for byte.

**Topics:** `flatten`, `alias`, zero-copy deserialization with `&str` and `Cow`, JSON Lines, reading only the fields you need, `RawValue`

## Learning Path

```
Challenge 1: Derive Basics
        ↓
Challenge 2: Enum Representations
        ↓
Challenge 3: Custom Formats
        ↓
Challenge 4: Real-World Payloads
```

The challenges build on each other, so they're best done in order. You should be comfortable with structs, enums and traits; challenge 4 also uses lifetimes.

## Working on a Challenge

```bash
./create_submission.sh crates/serde/challenge-1-derive-basics
cd crates/serde/challenge-1-derive-basics/submissions/<your-username>
cargo test
```

When the tests pass, open a pull request that adds only your `solution.rs`, the same as for the classic challenges. Each challenge's `hints.md` nudges you along when you're stuck, and its `learning.md` explains the ideas behind it.

## Patterns You'll Use Throughout

### Describe the Data, Let Serde Do the Rest

```rust
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Order {
    order_id: u64,
    #[serde(default)]
    items: Vec<Item>,
}

let order: Order = serde_json::from_str(json)?;
let json = serde_json::to_string(&order)?;
```

### Errors Say Where

```rust
let result: Result<Order, _> = serde_json::from_str(r#"{"items": []}"#);
// Err: missing field `orderId` at line 1 column 13
```

Parse straight into your types and serde_json tells you what was wrong and where. Keep its error, or wrap it, rather than replacing it with a message of your own.

### Comparing JSON in Tests

```rust
let written: Value = serde_json::from_str(&output)?;
assert_eq!(written, json!({ "orderId": 1, "items": [] }));
```

Comparing `serde_json::Value`s ignores key order and spacing, so a test checks the data rather than the formatting.

## Coming from Go

Serde's attributes do the job of `encoding/json`'s struct tags, with a few differences that matter in practice: names match exactly rather than case-insensitively, a missing field is an error unless it's optional or has a default, enums with data have first-class representations, and all of it is generated at compile time rather than found by reflection at runtime. Every challenge's `learning.md` has a "Coming from Go" section on the parts it covers.

## Resources

- [Serde](https://serde.rs/), the official guide
- [serde's API documentation](https://docs.rs/serde) and [serde_json's](https://docs.rs/serde_json/latest/serde_json/)
- [serde_with](https://docs.rs/serde_with/latest/serde_with/), ready-made helpers for common custom formats
