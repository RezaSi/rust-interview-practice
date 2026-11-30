# Learning Materials for Bank Account with Error Handling

## Errors Are Values

Rust has no exceptions. A function that can fail returns `Result<T, E>`: either `Ok(value)` or `Err(error)`. The caller can't get to the value without deciding what to do about the error, and the `?` operator makes the common decision, "pass it up", a single character:

```rust
fn pay(account: &BankAccount, amount: u64) -> Result<u64, AccountError> {
    account.withdraw(amount)?;   // on Err, return it from `pay` right here
    Ok(account.balance())
}
```

`panic!` still exists, but it's for bugs: broken invariants, impossible states. Running out of money isn't a bug, it's a normal outcome, so it's an error value.

## Designing an Error Enum

An enum lets each kind of failure carry exactly the data a caller might need:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    TooLong { length: usize, max: usize },
    InvalidChar(char),
}
```

Callers can `match` on it and react differently to each case, and the compiler tells them when a new variant is added. Compare that to returning a `String` message: the caller can only print it, or worse, parse it.

## `Display` and `std::error::Error`

Two traits make an error type behave like an error everywhere else in the ecosystem:

```rust
use std::fmt;

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "input is empty"),
            ParseError::TooLong { length, max } => {
                write!(f, "input is {length} characters long, the maximum is {max}")
            }
            ParseError::InvalidChar(c) => write!(f, "invalid character {c:?}"),
        }
    }
}

impl std::error::Error for ParseError {}
```

`Display` is the message for humans. `Error` marks the type as an error and can optionally expose an underlying cause through `source()` (challenge 12 uses that). Together they let your error go into a `Box<dyn std::error::Error>`, which is what application code often uses to collect errors from many libraries:

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let account = BankAccount::new("ACC001", "Alice", 100_000, 10_000)?;
    account.withdraw(500_000)?;
    Ok(())
}
```

When you need the concrete type back, `error.downcast_ref::<AccountError>()` gives it to you.

Formatting tip: `{:02}` pads a number to two digits with zeros, which is how `5` cents becomes `"05"`.

## In Real Projects

Writing `Display` by hand is good practice once. In real code, most libraries derive it with [`thiserror`](https://docs.rs/thiserror):

```rust
#[derive(Debug, thiserror::Error)]
pub enum AccountError {
    #[error("account id must not be empty")]
    EmptyId,
    #[error("amount {amount} exceeds the transaction limit of {limit}")]
    ExceedsLimit { amount: u64, limit: u64 },
}
```

Applications often use [`anyhow`](https://docs.rs/anyhow) instead, which is a convenient `Box<dyn Error>` with context messages attached.

## Money Isn't a Float

```rust
assert_ne!(0.1 + 0.2, 0.3); // 0.30000000000000004
```

Binary floating point can't represent most decimal fractions exactly, and the errors accumulate. Store money as an integer count of the smallest unit (cents here), or use a decimal type like [`rust_decimal`](https://docs.rs/rust_decimal). Using an unsigned integer also makes negative amounts impossible to express, so there's one less thing to validate.

## `Mutex<T>`

Rust's `Mutex` wraps the data it protects, so you can't touch the data without holding the lock:

```rust
use std::sync::Mutex;

let counter = Mutex::new(0u64);
{
    let mut guard = counter.lock().unwrap();
    *guard += 1;
} // guard dropped here, lock released
```

`lock()` returns a `Result` because of *poisoning*: if a thread panics while holding the lock, the data might be half-updated, so later `lock()` calls report it. Most code calls `unwrap()` or `expect()`, which turns a poisoned lock into another panic.

Because the methods take `&self` and the mutation happens through the `Mutex`, a `BankAccount` can be shared between threads through `&BankAccount` or `Arc<BankAccount>`. This is called *interior mutability*.

## Deadlocks and Lock Ordering

Holding two locks at once is where things go wrong:

```
thread 1: transfer A -> B     locks A, then wants B
thread 2: transfer B -> A     locks B, then wants A
```

Each thread holds the lock the other one needs, and neither will ever let go. Rust prevents data races at compile time, but not deadlocks.

The standard fix is a global lock order: whenever you need two locks, always take them in the same order, for example by account id. Then both transfers try to lock the lower id first, one of them waits, and the other finishes.

Locking the *same* mutex twice on one thread also hangs (std's `Mutex` isn't reentrant), which is why a transfer to the same account has to be rejected before taking any lock.

A transfer could also be written as `self.withdraw(amount)?; to.deposit(amount)`, which never holds two locks. It doesn't deadlock, but for a moment the money is in neither account, and anyone summing balances at that moment sees money missing. Holding both locks makes the transfer atomic. Real banks avoid both problems with a ledger: a transfer is one record, and balances are computed from the records.

## Coming from Go

If you solved this challenge in the Go track:

- **Error types:** Go's version defines four struct types that each implement `Error() string`, and callers use `errors.As` to find out which one they got. In Rust, one enum lists every case, `match` handles them, and the compiler checks that none is forgotten.
- **Negative amounts:** Go checks for them at runtime with a `NegativeAmountError`. With `u64` cents, a negative amount doesn't type-check.
- **Locks:** a Go `sync.Mutex` sits next to the fields it protects, and nothing stops code from reading `account.Balance` without locking it. Rust's `Mutex<u64>` makes the balance unreachable without the lock.
- **Deadlocks:** identical in both languages. Go's runtime only reports `all goroutines are asleep - deadlock!` when every goroutine is stuck, so a deadlock in a server usually just looks like requests hanging. The lock-ordering fix is the same.
- **Wrapping:** `fmt.Errorf("transfer failed: %w", err)` corresponds to an error variant that holds its cause and returns it from `source()`.

## Further Reading

- [The Rust Book: Recoverable Errors with `Result`](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)
- [The Rust Book: To `panic!` or Not to `panic!`](https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html)
- [`std::error::Error`](https://doc.rust-lang.org/std/error/trait.Error.html)
- [The Rust Book: Shared-State Concurrency](https://doc.rust-lang.org/book/ch16-03-shared-state.html)
- [`std::sync::Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html), including the section on poisoning
