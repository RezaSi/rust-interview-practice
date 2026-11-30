---
name: go-to-rust
description: Move Go knowledge or Go code to idiomatic Rust - a concept map from Go to Rust, a step-by-step porting workflow, and the traps Go developers fall into. Use when someone is rewriting Go code in Rust, asks "how do I do X from Go in Rust", or is a Go developer learning Rust.
---

# From Go to Rust

Most bad Rust written by Go developers is Go transliterated line by line: pointers become `Arc<Mutex<_>>`, `(T, error)` becomes `Result<T, String>`, and every struct field is `pub`. It compiles and it's miserable to work with. A port that feels native starts from the question Go never makes you answer: who owns this data?

## Concept map

| Go | Rust | Notes |
|----|------|-------|
| `struct` + methods | `struct` + `impl` | `&self` reads, `&mut self` writes, `self` consumes. There's no pointer-vs-value receiver choice; mutability is the choice. |
| exported `Name` | `pub fn name` | Privacy is per module, not per package. |
| `interface` (implicit) | `trait` (explicit `impl Trait for Type`) | Small traits, like small interfaces. Static dispatch with generics (`fn f(x: impl Shape)`), dynamic with `Box<dyn Shape>` / `&dyn Shape`. |
| struct embedding | composition | Hold the inner value in a field and delegate. `Deref` is for smart pointers, not for faking inheritance. |
| zero values | `Default`, `Option<T>` | No implicit zero values. A field that may be absent is `Option<T>`; "empty but valid" is `Default`. |
| `nil` | `Option<T>` | Pointers, maps and slices can't be nil. |
| `(T, error)` | `Result<T, E>` | `?` replaces `if err != nil { return err }`. |
| sentinel errors, `errors.Is` | enum variants, `matches!` | `pub enum StoreError { NotFound(u64), Conflict { .. } }` |
| `errors.As`, wrapped errors | `Error::source()`, `downcast_ref` | `fmt.Errorf("...: %w", err)` maps to a variant holding the source, or `anyhow::Context` in applications. |
| `panic` / `recover` | `panic!` for bugs only | Recovering from panics isn't control flow in Rust. Use `Result`. |
| `defer` | `Drop` (RAII) | Locks unlock, files close and guards restore state when they go out of scope. |
| slices `[]T` | `Vec<T>` (owned), `&[T]` / `&mut [T]` (borrowed) | No `append` aliasing surprises; the borrow checker stops you from holding a view while growing the vector. |
| `map[K]V` | `HashMap<K, V>`, `BTreeMap<K, V>` | `entry()` replaces the "check, then insert" dance. `BTreeMap` when you need sorted iteration. |
| `string`, `[]byte`, `rune` | `String`/`&str` (always UTF-8), `Vec<u8>`/`&[u8]`, `char` | `s.len()` is bytes in both languages; `s.chars()` is Go's `range s`. Indexing a `str` by position isn't allowed. |
| `int` | `i32`, `i64`, `usize`, ... | Pick a width. `usize` for lengths and indexes. No implicit conversions. Overflow panics in debug builds. |
| goroutine | `std::thread::spawn` / `std::thread::scope`, or `tokio::spawn` | Threads for CPU work and modest concurrency; async tasks for lots of I/O. `scope` lets threads borrow local data safely. |
| channels | `std::sync::mpsc`, `tokio::sync::{mpsc, oneshot, broadcast, watch}`, `crossbeam-channel` | A channel closes when the last sender is dropped; there's no `close()`. |
| `select` | `tokio::select!`, `crossbeam_channel::select!` | std's `mpsc` has no select. |
| `sync.Mutex` | `Mutex<T>` | The data lives *inside* the mutex. You can't touch it without the lock. |
| `sync.RWMutex` | `RwLock<T>` | |
| `sync.WaitGroup` | `thread::scope`, `JoinHandle::join`, `tokio::task::JoinSet` | |
| `sync.Once` | `OnceLock`, `LazyLock` | `static RE: LazyLock<Regex> = LazyLock::new(|| ...)` |
| `atomic` | `std::sync::atomic` | Same ideas, explicit memory ordering. |
| `context.Context` | `tokio_util::sync::CancellationToken`, `tokio::time::timeout` | Cancellation is a token you pass or a future you drop. Request-scoped values are plain parameters or extractor state. |
| `time.Duration` | `std::time::Duration` | `Instant` for measuring, `SystemTime` for wall clock. |
| generics with type sets | generics with trait bounds | `fn max<T: PartialOrd + Copy>(xs: &[T]) -> Option<T>`. Monomorphized, like Go's GC-shape stenciling but always fully specialized. |
| `go test`, table tests | `#[test]`, a `for` over an array of cases | Integration tests live in `tests/`; unit tests in a `#[cfg(test)] mod tests`. |
| `testing.B` | `criterion`, `divan`, `std::hint::black_box` | |
| `gofmt`, `go vet`, staticcheck | `rustfmt`, `clippy` | |
| modules, `go.mod` | crates, `Cargo.toml`, workspaces | |
| build tags | `#[cfg(...)]`, Cargo features | |
| `//go:embed` | `include_str!`, `include_bytes!`, `rust-embed` | |
| `encoding/json` + struct tags | `serde` + `serde_json` derive attributes | `json:"user_name,omitempty"` ≈ `#[serde(rename = "user_name", skip_serializing_if = "Option::is_none")]` |
| `net/http`, gin, echo | `axum` (on `hyper` + `tower`) | Middleware is a `tower` layer; handlers are async functions whose arguments are extractors. |
| `database/sql`, gorm | `sqlx`, `rusqlite`, `diesel`, `sea-orm` | |
| cobra | `clap` (derive API) | |
| logrus, zap | `tracing` | Spans carry context the way loggers with fields do in Go. |

## Porting workflow

1. **Write down the contract.** For the Go code you're porting: inputs, outputs, every error it can return, what's shared between goroutines and who writes to it. This list becomes your Rust types.
2. **Port the tests first.** Turn the Go table tests into Rust tests. They're your proof that behavior survived the rewrite.
3. **Design the types before the functions.**
   - Who owns each piece of data? Usually exactly one owner, with borrows for everyone else.
   - What's shared across threads? Prefer passing ownership through channels, or scoped threads borrowing data, over `Arc<Mutex<_>>` on everything.
   - Which states are impossible? Encode them out: an enum instead of a struct with a `status string` and fields that are only sometimes valid.
   - What can fail, and how would a caller react? That's your error enum.
4. **Port function by function and let the compiler drive.** Each borrow checker error is a question about ownership the Go code never had to answer. Answer it, don't silence it.
5. **Remove the Go accent.**
   - `fn get_user(id: u64) -> (Option<User>, Option<Error>)` → `fn user(&self, id: u64) -> Result<User, UserError>`
   - getters named `GetX` → `x()`
   - `for i := 0; i < len(xs); i++` → iterators
   - `interface{}` / `any` → a generic or an enum of the real cases
   - "constructor returns pointer" → `fn new(...) -> Self`, or `-> Result<Self, E>` when it validates
6. **Run clippy** (`cargo clippy --all-targets -- -D warnings`). It catches most of the remaining Go-isms.
7. **Compare behavior** against the original with the ported tests, and benchmark if speed was the reason for the rewrite. Build with `--release` before comparing numbers.

## Traps Go developers fall into

- **`Arc<Mutex<_>>` everywhere.** Go shares memory freely, so ports share everything. Most of the time one owner plus messages, or a scoped borrow, is simpler and faster.
- **Graphs and trees with pointers.** Parent pointers and doubly linked structures fight the borrow checker. Use indices into a `Vec` (an arena) or `petgraph`.
- **Lifetimes in long-lived structs.** Storing `&'a str` in application state spreads lifetimes everywhere. Own the data (`String`) unless profiling says otherwise.
- **Async by default.** Go makes every blocking call cheap. In Rust, async is for I/O-heavy concurrency; a CLI or a CPU-bound tool is often simpler with threads or no concurrency at all.
- **Blocking inside async.** `std::thread::sleep`, `std::fs`, or a `std::sync::Mutex` held across `.await` in a tokio task stalls the runtime. Go's scheduler hides this; tokio's doesn't.
- **`unwrap()` as `if err != nil { panic(err) }`.** Fine in tests and quick prototypes, a bug in a library.
- **`String` everywhere.** Take `&str` in parameters; return `String` when you create new text.
- **Expecting map iteration order.** Random in both languages. `BTreeMap` or sorting when order matters.

## Practicing this in the repo

Every challenge in this repository has a Go twin in [go-interview-practice](https://github.com/RezaSi/go-interview-practice), and every `learning.md` ends with a "Coming from Go" section. Good pairs to compare:

- errors and `Result`: challenge 7 (bank account), 12 (pipeline errors)
- interfaces vs traits: challenge 10 (shapes), 9 (repository pattern)
- goroutines and channels: challenge 4, 8 (chat server), 11 (aggregator)
- `context.Context` vs cancellation tokens: challenge 30, then the tokio track
- gin vs axum, encoding/json vs serde, cobra vs clap: the crate tracks under `crates/`
