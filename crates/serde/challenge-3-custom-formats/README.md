[View the Scoreboard](SCOREBOARD.md)

# Serde Challenge 3: Custom Formats

Derive covers most types, but sooner or later a format wants something it can't produce on its own: a duration written as `1h30m`, a value that has to be checked before it's accepted, bytes as hex, or a field that people write in two different ways. Serde has a tool for each of these, from a one-line attribute to a hand-written `Deserialize` with a `Visitor`. In this challenge you'll read and write a job for a task scheduler that needs all of them.

## Challenge Requirements

A job's JSON uses camelCase keys: `name`, `timeout`, `retryDelay`, `owner`, `color` and `checksum`.

- **Durations** (`timeout`, `retryDelay`) are strings like `"1h30m"`, written and read by `format_duration` and `parse_duration`.
  - `format_duration` writes hours, minutes, seconds and milliseconds, largest first, and leaves out the units that are zero: `1h30m`, `45s`, `250ms`, `1h1m1s5ms`. Zero is `0s`. Anything below a millisecond is dropped.
  - `parse_duration` reads one or more parts, each a number followed by a unit: `h`, `m`, `s` or `ms`. Units come in that order, each at most once, so `90m` and `1h0m5s` are fine but `30m1h` and `1h1h` aren't. No spaces, signs or decimals. A duration too large to hold is an error, not a panic.
  - A bad duration in a job is an error whose message includes `DurationError`'s: ``invalid duration `1x` ``.
- **The owner** is an `Email`, which can only be created through `Email::try_from`. It accepts an address with exactly one `@`, something before it, a domain after it that contains a dot and doesn't start or end with one, and no whitespace anywhere. A bad address in a job is an error whose message includes `InvalidEmail`'s: ``invalid email address `ops` ``.
- **The color** is written as `"#rrggbb"` in lowercase hex. When reading, it can also be capital hex, `"#FF8800"`, or an array of three numbers from 0 to 255, `[255, 136, 0]`. Anything else is an error, reported with serde's standard wording: an array of the wrong size is an `invalid length` error, a string that isn't a color an `invalid value` error, and anything that's neither a string nor an array an `invalid type` error.
- **The checksum** is bytes written as a string of lowercase hex digits, two per byte. Capital digits are fine when reading; an odd number of digits, or anything that isn't a hex digit, is an error.

## Types and Function Signatures

```rust
pub struct Job {
    pub name: String,
    pub timeout: Duration,
    pub retry_delay: Duration,
    pub owner: Email,
    pub color: Color,
    pub checksum: Vec<u8>,
}

pub struct Email(String);          // as_str() is provided

impl TryFrom<String> for Email {
    type Error = InvalidEmail;
}

pub struct InvalidEmail(pub String);
pub struct DurationError(pub String);

pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

pub fn format_duration(duration: Duration) -> String;
pub fn parse_duration(text: &str) -> Result<Duration, DurationError>;
pub fn parse_job(json: &str) -> Result<Job, serde_json::Error>;
pub fn job_to_json(job: &Job) -> String;
```

`InvalidEmail` and `DurationError` already implement `Display` and `std::error::Error`.

## Examples

```json
{
  "name": "nightly-backup",
  "timeout": "1h30m",
  "retryDelay": "250ms",
  "owner": "ops@example.com",
  "color": "#ff8800",
  "checksum": "9f86d081"
}
```

is a job with a timeout of 5,400 seconds, a retry delay of 250 milliseconds, the color `Color { r: 255, g: 136, b: 0 }` and the checksum `[0x9f, 0x86, 0xd0, 0x81]`. The same job with `"color": [255, 136, 0]` is the same job.

```rust
format_duration(Duration::from_secs(90));   // "1m30s"
parse_duration("1h0m5s");                   // Ok(3,605 seconds)
parse_duration("5ms");                      // Ok(5 milliseconds), not 5 minutes
parse_duration("30m1h");                    // Err(DurationError("30m1h"))
```

## Testing Requirements

Your solution must pass tests for:

- formatting durations with the largest units first, zero as `0s`, and below-millisecond parts dropped
- parsing every unit, telling `m` from `ms`, and rejecting malformed and too-large durations
- durations surviving a round trip through text
- accepting ordinary email addresses and rejecting malformed ones
- reading a job with every custom format, a color written as an array, and capital hex digits
- rejecting a bad duration, owner, color or checksum, with messages that say what was wrong
- writing a job in exactly the formats above, and jobs surviving a round trip through JSON

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh crates/serde/challenge-3-custom-formats` from the repository root. It copies the starter code to `crates/serde/challenge-3-custom-formats/submissions/<your-username>/solution.rs`.
- **Implement** the functions, `Email::try_from` and the serde support for each format.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd crates/serde/challenge-3-custom-formats/submissions/<your-username>
cargo test
```

Or from the challenge's directory:

```bash
./run_tests.sh <your-username>
```

The first build compiles serde and serde_json, which takes a little while. Later runs only recompile your code.
