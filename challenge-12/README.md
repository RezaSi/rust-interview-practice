[View the Scoreboard](SCOREBOARD.md)

# Challenge 12: File Processing Pipeline with Advanced Error Handling

## Problem Statement

Build a small data pipeline: read CSV records, run them through a series of stages that check or change them, and write the result. When something fails, the error has to say exactly where and why, and keep the original cause available to whoever handles it.

This is the Rust counterpart of Go's `%w`, `errors.Is` and `errors.As`:

- **Wrapping:** an error can expose the error that caused it through `std::error::Error::source()`. Following that chain from the outermost error inward is how you print "what happened" at every level.
- **Inspecting:** `downcast_ref::<T>()` checks whether an error in the chain is of a concrete type, like `errors.As`.
- **Std traits for I/O:** the pipeline reads from any `std::io::Read` and writes to any `std::io::Write`, so a file, a network socket or a byte slice all work.

## Types and Function Signatures

```rust
pub type StageError = Box<dyn Error + Send + Sync>;

pub struct Record { pub fields: Vec<(String, String)> }   // get() and set() are provided

pub trait Stage {
    fn name(&self) -> String;
    fn apply(&self, record: Record) -> Result<Record, StageError>;
}

pub struct MissingField(pub String);                       // provided, with Display and Error
pub struct InvalidNumber { pub field: String, pub value: String, pub source: ParseIntError }

pub enum PipelineError {
    Read(io::Error),
    EmptyInput,
    Parse { line: usize, expected: usize, found: usize },
    Stage { line: usize, stage: String, source: StageError },
    Write(io::Error),
}

pub fn error_chain(error: &dyn Error) -> Vec<String>

pub struct Required(pub &'static str);    // impl Stage
pub struct ParseInt(pub &'static str);    // impl Stage
pub struct Uppercase(pub &'static str);   // impl Stage

pub struct Pipeline { /* stages */ }
impl Pipeline {
    pub fn new() -> Self                                   // provided
    pub fn stage(self, stage: impl Stage + 'static) -> Self  // provided
    pub fn run(&self, input: impl Read, output: impl Write) -> Result<usize, PipelineError>
}
```

## Requirements

**Errors**

1. `InvalidNumber` displays as `` field `age` is not a whole number: "abc" `` (the value in quotes, as `{:?}` prints it) and returns its `ParseIntError` from `source()`.
2. `PipelineError` displays only what went wrong at its own level, and exposes the cause through `source()`. It doesn't repeat the cause's message (that's what the chain is for):

| Variant | `Display` | `source()` |
|---------|-----------|------------|
| `Read(e)` | `failed to read input` | `e` |
| `EmptyInput` | `input is empty` | none |
| `Parse { line: 3, expected: 4, found: 3 }` | `line 3: expected 4 fields, found 3` | none |
| `Stage { line: 3, stage: "parse age", source }` | `` line 3: stage `parse age` failed `` | `source` |
| `Write(e)` | `failed to write output` | `e` |

3. `error_chain` returns the message of the error and of every error behind it, outermost first.

**Stages**

4. `Required(field)` fails with `MissingField(field)` if the field is absent, empty or only whitespace, and otherwise passes the record through.
5. `ParseInt(field)` trims the value, parses it as an `i64` and writes it back in canonical form (`"030"` becomes `"30"`, `"+5"` becomes `"5"`). A value that doesn't parse fails with `InvalidNumber`; a missing one with `MissingField`.
6. `Uppercase(field)` uppercases the value (Unicode-aware: `ñandú` becomes `ÑANDÚ`), or fails with `MissingField`.

**Pipeline** (`run`)

7. The input is CSV without quoting: the first non-blank line is the header with the field names, every other non-blank line is a record. Values are split on `,` and kept as they are. Blank lines are skipped, but still count for line numbers, which start at 1.
8. A record with a different number of fields than the header fails with `Parse`. No header at all fails with `EmptyInput`.
9. Every stage runs on every record, in the order the stages were added. A stage failure becomes `PipelineError::Stage` with the line number and the stage's `name()`.
10. The output is the header and then every record, fields in header order, joined with `,`, each line ending in `\n`.
11. All or nothing: if anything fails, nothing is written. On success, return the number of records written.
12. Input that can't be read, including input that isn't valid UTF-8, fails with `Read`. Output that can't be written fails with `Write`.

## Example

```rust
let pipeline = Pipeline::new()
    .stage(Required("email"))
    .stage(ParseInt("age"))
    .stage(Uppercase("name"));

let input = "id,name,email,age\n1,alice,alice@example.com,030\n2,bob,bob@example.com,abc\n";
let mut output = Vec::new();

match pipeline.run(input.as_bytes(), &mut output) {
    Ok(count) => println!("wrote {count} records"),
    Err(error) => {
        for (depth, message) in error_chain(&error).iter().enumerate() {
            println!("{}{message}", "  ".repeat(depth));
        }
    }
}
// line 3: stage `parse age` failed
//   field `age` is not a whole number: "abc"
//     invalid digit found in string
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 12` from the repository root. It copies the starter code to `challenge-12/submissions/<your-username>/solution.rs`.
- **Implement** everything marked with `todo!()`.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-12/submissions/<your-username>
cargo test
```

Or from the `challenge-12/` directory:

```bash
./run_tests.sh <your-username>
```
