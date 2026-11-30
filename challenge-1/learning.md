# Learning Materials for Sum of Two Numbers

## Functions in Rust

Functions are declared with `fn`. Every parameter needs a type, and the return type comes after `->`:

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

There is no `return` here. A block evaluates to its last expression, and the function body is a block, so `a + b` is the return value. Add a semicolon and it becomes a statement that evaluates to `()`, which is why this doesn't compile:

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b; // error[E0308]: mismatched types, expected `i32`, found `()`
}
```

You still use `return` for early exits, for example inside a loop or after a guard check.

Items are private to their module by default. `pub fn` makes the function visible outside the crate, which matters here: the tests in `tests/solution_test.rs` are compiled as a separate crate and can only call your `pub` functions.

## Integer Types

Rust has fixed-size integers in signed (`i8`, `i16`, `i32`, `i64`, `i128`) and unsigned (`u8` to `u128`) flavors, plus `isize` and `usize`, which match the pointer width and are used for lengths and indexes. An integer literal with no other context is an `i32`.

There are no implicit conversions between them, not even widening ones:

```rust
let small: i32 = 10;
let big: i64 = 20;
// let total = small + big;     // error: mismatched types
let total = i64::from(small) + big; // fine, lossless
let narrowed = big as i32;          // compiles, but `as` silently truncates
```

Prefer `From`/`TryFrom` over `as` when a conversion could lose information. `i32::try_from(big)` gives you a `Result` instead of a surprise.

## What Happens on Overflow

`i32::MAX` is 2,147,483,647. Adding 1 to it in a debug build (what `cargo test` and `cargo run` use by default) panics:

```
thread 'main' panicked at src/main.rs:3:13:
attempt to add with overflow
```

In a release build the check is off and the value wraps around to `i32::MIN`. Code shouldn't depend on either behavior by accident, so integer types give you methods that make the intent explicit:

| Method | `i32::MAX + 1` gives | Use it when |
|--------|----------------------|-------------|
| `checked_add` | `None` | overflow means the input was invalid |
| `wrapping_add` | `i32::MIN` | you want modular arithmetic, like in hashes |
| `saturating_add` | `i32::MAX` | clamping is the right answer, like a volume knob |
| `overflowing_add` | `(i32::MIN, true)` | you need both the result and the flag |

The same family exists for `sub`, `mul`, `div`, `pow` and friends.

## `Option` in One Paragraph

Rust has no null. A value that might be missing has the type `Option<T>`, an enum with two variants: `Some(value)` and `None`. The compiler won't let you use the `T` inside until you've handled the `None` case:

```rust
match checked_sum(a, b) {
    Some(total) => println!("total is {total}"),
    None => println!("that doesn't fit in an i32"),
}
```

`Option` also has many helper methods (`unwrap_or`, `map`, `ok_or`, ...), which you'll use all the time in later challenges.

## Running the Tests

`cargo test` compiles the crate and the test files in `tests/`, then runs every function marked `#[test]`. A test passes if it returns without panicking, and `assert_eq!(left, right)` panics with both values printed when they differ:

```rust
#[test]
fn adds_two_numbers() {
    assert_eq!(sum(2, 3), 5);
}
```

Run a single test by passing part of its name: `cargo test overflow`.

## Coming from Go

If you solved this challenge in the Go track, a few things work differently:

- **Exporting:** Go exports by capitalising the name (`Sum`). Rust uses the `pub` keyword and keeps function names in `snake_case`.
- **Overflow:** Go's integers wrap silently in every build. Rust panics in debug builds and makes you pick `checked_`, `wrapping_` or `saturating_` when overflow is expected.
- **Missing values:** where Go returns `(value, ok)`, Rust returns `Option<T>`. You can't forget to check `ok`, because the value isn't reachable until you do.
- **Integer sizes:** Go's `int` is 64 bits on most machines. Rust makes you choose; `i32` is the default for literals, `usize` for anything that indexes or counts memory.

## Further Reading

- [The Rust Book: Data Types](https://doc.rust-lang.org/book/ch03-02-data-types.html), including the section on integer overflow
- [The Rust Book: Functions](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html)
- [The Rust Book: The `Option` Enum](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html#the-option-enum-and-its-advantages-over-null-values)
- [`i32::checked_add` in the standard library docs](https://doc.rust-lang.org/std/primitive.i32.html#method.checked_add)
- [The Rust Book: How to Write Tests](https://doc.rust-lang.org/book/ch11-01-writing-tests.html)
