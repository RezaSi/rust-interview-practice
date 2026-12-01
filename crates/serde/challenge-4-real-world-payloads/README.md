[View the Scoreboard](SCOREBOARD.md)

# Serde Challenge 4: Real-World Payloads

Data in production is messier than the documentation suggests. Records carry keys nobody declared, fields get renamed between versions while old exports stay around, one line in a million is broken, and some payloads have to be passed on byte for byte because a signature covers them. Large inputs also make copying every string expensive. In this challenge you'll read a log export and webhook deliveries with all of that in mind.

## Challenge Requirements

The types are in the starter code. Add the derives and serde attributes they need, and implement the functions.

- **Log records** are JSON objects with four known keys: `ts` (the timestamp), `level`, `service` and `msg`.
  - Older exports call `ts` `time` and `msg` `message`; both names are accepted.
  - Levels are `"trace"`, `"debug"`, `"info"`, `"warn"` and `"error"`, and older exports write `"warning"` for `"warn"`. Any other level is an error, as is a record missing one of the four keys.
  - Every other key goes into `fields`, with its value as a `serde_json::Value`.
  - Records borrow from the text they're parsed from. `service` is a `&str` pointing into the input; service names never contain escape sequences, and one that does is an error. `message` is a `Cow<str>` that borrows when the message has no escape sequences and owns the unescaped text when it does.
- **`parse_export`** reads one record per line. Blank lines are skipped. A line that isn't a valid record doesn't stop the export: it's reported in `errors` with its line number, counting from 1 and counting blank lines too, and serde_json's error message. `\r\n` line endings work too.
- **`count_levels`** counts the records of each level, looking only at `level`: a line counts if it's a JSON object with a known level, even if the rest of it isn't a valid record. Lines that aren't JSON, or have no known level, are skipped.
- **Webhook deliveries** are objects with an `id`, an `event` and a `payload`. The payload can be any JSON value, and `parse_delivery` keeps it exactly as it was sent, as a `&RawValue` borrowed from the input: same spacing, same key order, same number formatting. A payload that isn't valid JSON is an error.

## Types and Function Signatures

```rust
pub enum Level { Trace, Debug, Info, Warn, Error }

pub struct LogRecord<'a> {
    pub timestamp: u64,
    pub level: Level,
    pub service: &'a str,
    pub message: Cow<'a, str>,
    pub fields: BTreeMap<String, Value>,
}

pub struct Export<'a> {
    pub records: Vec<LogRecord<'a>>,
    pub errors: Vec<(usize, String)>,
}

pub struct Delivery<'a> {
    pub id: &'a str,
    pub event: &'a str,
    pub payload: &'a RawValue,
}

pub fn parse_record(line: &str) -> Result<LogRecord<'_>, serde_json::Error>;
pub fn parse_export(input: &str) -> Export<'_>;
pub fn count_levels(input: &str) -> BTreeMap<Level, usize>;
pub fn parse_delivery(json: &str) -> Result<Delivery<'_>, serde_json::Error>;
```

`RawValue` needs serde_json's `raw_value` feature, which the challenge's `Cargo.toml` turns on.

## Examples

An export with one record in the current format, one in the old format and one broken line:

```text
{"ts": 1700000000, "level": "error", "service": "checkout", "msg": "payment declined", "orderId": 4521, "attempt": 2}
{"time": 1600000000, "level": "warning", "service": "billing", "message": "retrying"}
{"ts": 1700000005, "level": "info", "service": "checkout"
```

gives two records and one error, on line 3. The first record's `fields` are `{"attempt": 2, "orderId": 4521}`.

A webhook delivery:

```json
{"id": "dlv_1", "event": "order.created", "payload": {"total": 10.50, "items": [1, 2]}}
```

`parse_delivery` keeps the payload as the exact text `{"total": 10.50, "items": [1, 2]}`, so `10.50` doesn't turn into `10.5`.

## Testing Requirements

Your solution must pass tests for:

- reading a record's known fields, every level, and the older field names
- keeping every other key in `fields`
- rejecting a record that's missing a known field or has an unknown level
- borrowing the service name from the input, and the message when it has no escapes
- reading an export line by line, skipping blank lines while still counting them, reporting bad lines and carrying on, and handling `\r\n`
- counting levels from records that are broken everywhere but the level
- keeping a delivery's payload exactly as sent, whatever JSON it is, and rejecting a broken or missing payload

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh crates/serde/challenge-4-real-world-payloads` from the repository root. It copies the starter code to `crates/serde/challenge-4-real-world-payloads/submissions/<your-username>/solution.rs`.
- **Add** the derives and attributes, and implement the functions.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd crates/serde/challenge-4-real-world-payloads/submissions/<your-username>
cargo test
```

Or from the challenge's directory:

```bash
./run_tests.sh <your-username>
```

The first build compiles serde and serde_json, which takes a little while. Later runs only recompile your code.
