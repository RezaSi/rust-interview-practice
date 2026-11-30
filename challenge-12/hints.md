# Hints for File Processing Pipeline with Advanced Error Handling

## Hint 1: `source()` Returns a Reference to the Cause
`fn source(&self) -> Option<&(dyn Error + 'static)>` just hands out a reference to a field: `Some(&self.source)`. For the enum, `match` on the variant; `Read` and `Write` both hold an `io::Error`, so one arm can cover both: `PipelineError::Read(e) | PipelineError::Write(e) => Some(e)`. A boxed source needs `.as_ref()` to turn the `Box<dyn Error + ...>` into a `&dyn Error`.

## Hint 2: Walking the Chain
```rust
let mut messages = vec![error.to_string()];
let mut current = error.source();
while let Some(cause) = current {
    messages.push(cause.to_string());
    current = cause.source();
}
```

## Hint 3: One Helper for "Missing or Empty"
All three stages need the same lookup. A helper `fn field<'r>(record: &'r Record, name: &str) -> Result<&'r str, MissingField>` built from `record.get(name)`, a `filter` for blank values and `ok_or_else` keeps the stages short. Because `Box<dyn Error + Send + Sync>` implements `From` for any error type, `?` converts a `MissingField` into a `StageError` automatically.

## Hint 4: Wrapping the Parse Error
`str::parse::<i64>()` fails with a `ParseIntError`. Don't throw it away: `map_err` it into an `InvalidNumber` that stores it in `source`, then `?` turns that into a `StageError`.

## Hint 5: Mapping I/O Errors
`Read` and `Write` both wrap `io::Error`, so a single `From<io::Error>` impl can't know which one you mean. Use `map_err(PipelineError::Read)` and `map_err(PipelineError::Write)` at the two call sites instead. (A tuple variant's name works as a function.) `read_to_string` already fails with `ErrorKind::InvalidData` for input that isn't UTF-8.

## Hint 6: Line Numbers and Blank Lines
Number the lines *before* skipping blank ones: `text.lines().enumerate().map(|(i, line)| (i + 1, line)).filter(...)`. Filtering first would renumber everything after a blank line.

## Hint 7: All or Nothing
Build the complete output in a `String` while processing, and only call `output.write_all(...)` after the last record succeeded. Returning early with `?` from the loop then leaves the writer untouched.
