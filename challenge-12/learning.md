# Learning Materials for File Processing Pipeline with Advanced Error Handling

## The `Error` Trait and Error Chains

`std::error::Error` asks for `Debug` and `Display`, and offers one optional method:

```rust
pub trait Error: Debug + Display {
    fn source(&self) -> Option<&(dyn Error + 'static)> { None }
}
```

`source()` returns the lower-level error that caused this one, if any. Each error in the chain answers "what failed at my level", and following `source()` answers "and why":

```
line 3: stage `parse age` failed            <- PipelineError
  field `age` is not a whole number: "abc"  <- InvalidNumber
    invalid digit found in string           <- ParseIntError
```

Implementing it is usually a single line per variant:

```rust
impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ConfigError::Io(e) => Some(e),
            ConfigError::Parse { source, .. } => Some(source),
            ConfigError::MissingKey(_) => None,
        }
    }
}
```

## Don't Repeat the Cause in `Display`

If `PipelineError` printed `line 3: stage failed: field age is not a whole number: invalid digit...` *and* returned the same errors from `source()`, anything that prints the whole chain would show each message twice. The convention in the Rust ecosystem: an error either exposes its cause through `source()` or includes it in its message, not both. Exposing it is the better choice, because callers can then inspect the cause and not only read it.

## `?`, `From` and `map_err`

The `?` operator converts errors with `From` on the way out:

```rust
impl From<io::Error> for ConfigError {
    fn from(e: io::Error) -> Self { ConfigError::Io(e) }
}

fn load(path: &str) -> Result<String, ConfigError> {
    Ok(std::fs::read_to_string(path)?) // io::Error becomes ConfigError::Io
}
```

That only works when one source type maps to one variant. In this challenge, `io::Error` can mean either "couldn't read" or "couldn't write", so each call site says which with `map_err`:

```rust
input.read_to_string(&mut text).map_err(PipelineError::Read)?;
```

A tuple variant like `PipelineError::Read` is also a function from its field to the enum, so it can be passed directly to `map_err`.

## `Box<dyn Error + Send + Sync>`

When code needs to accept errors of types it doesn't know in advance, like plug-in stages here, the usual type is `Box<dyn Error + Send + Sync>`. Any error type converts into it with `?`, thanks to a `From` impl in the standard library. The `Send + Sync` part lets the error move across threads, which libraries like `anyhow` and most async code expect.

## Downcasting: Rust's `errors.As`

To ask "is there a `ParseIntError` somewhere in this chain?", walk it and try `downcast_ref` at each step:

```rust
let mut current: Option<&(dyn Error + 'static)> = Some(&error);
while let Some(e) = current {
    if let Some(parse) = e.downcast_ref::<ParseIntError>() {
        println!("bad number: {:?}", parse.kind());
    }
    current = e.source();
}
```

Downcasting needs the `'static` bound (the type has to be identifiable at runtime), which is why `source()` returns `dyn Error + 'static`. When you own the error type, matching on its variants is better than downcasting: the compiler checks those.

## Reading and Writing with Std Traits

Accepting `impl Read` and `impl Write` instead of file paths makes code easy to reuse and to test:

```rust
pipeline.run(File::open("in.csv")?, File::create("out.csv")?)?;    // files
pipeline.run(stdin().lock(), stdout().lock())?;                     // a shell filter
pipeline.run("id,name\n1,ferris\n".as_bytes(), &mut Vec::new())?;  // tests
```

`&[u8]` implements `Read`, and `Vec<u8>` implements `Write`. The tests also use tiny hand-written `Read` and `Write` impls that always fail, the easiest way to test error paths you can't trigger with a real disk.

`read_to_string` fails with `io::ErrorKind::InvalidData` if the bytes aren't UTF-8. `write_all` keeps calling `write` until every byte is written or an error happens; a plain `write` may write only part of the buffer.

## All or Nothing

Buffering the whole output in memory and writing it once at the end means a failure in record 9,000 doesn't leave 8,999 records in the output. For files, the robust version of the same idea is to write to a temporary file next to the destination and rename it into place when done; a rename on the same filesystem is atomic. The [`tempfile`](https://docs.rs/tempfile) crate's `NamedTempFile::persist` does exactly that.

## In Real Projects

Most libraries derive all of this with [`thiserror`](https://docs.rs/thiserror):

```rust
#[derive(Debug, thiserror::Error)]
pub enum PipelineError {
    #[error("failed to read input")]
    Read(#[source] io::Error),
    #[error("line {line}: stage `{stage}` failed")]
    Stage { line: usize, stage: String, #[source] source: StageError },
}
```

Applications often use [`anyhow`](https://docs.rs/anyhow), which adds context as it propagates (`.context("loading config")?`) and prints the whole chain with `{:#}`, much like a wrapped Go error.

## Coming from Go

If you solved this challenge in the Go track:

- **Wrapping:** `fmt.Errorf("stage %s: %w", name, err)` creates a chain that `errors.Unwrap` follows. In Rust the chain is `source()`, and the wrapping error is usually a proper type with fields instead of a formatted string.
- **Messages:** Go's convention is to put the cause's text into the wrapping message (`open config: no such file or directory`). Rust std-style errors keep each level's message separate and let the reader walk the chain; `anyhow`'s `{:#}` gives you the Go-style one-liner when you want it.
- **`errors.Is`:** for your own errors, match on the enum variant; for others, downcast and compare.
- **`errors.As`:** `downcast_ref::<T>()` while walking `source()`.
- **Sentinel errors:** `var ErrMissingField = errors.New(...)` corresponds to a unit-like struct or an enum variant. Since it's a type, it can carry the field name too, as `MissingField` does.
- **Interfaces for I/O:** Go has `io.Reader` and `io.Writer`; Rust has `std::io::Read` and `std::io::Write`, used the same way.

## Further Reading

- [`std::error::Error`](https://doc.rust-lang.org/std/error/trait.Error.html), including the section on `source`
- [The Rust Book: Recoverable Errors with `Result`](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)
- [Rust by Example: Wrapping errors](https://doc.rust-lang.org/rust-by-example/error/multiple_error_types/wrap_error.html)
- [`std::io::Read`](https://doc.rust-lang.org/std/io/trait.Read.html) and [`std::io::Write`](https://doc.rust-lang.org/std/io/trait.Write.html)
- [The `thiserror` crate](https://docs.rs/thiserror) and [the `anyhow` crate](https://docs.rs/anyhow)
