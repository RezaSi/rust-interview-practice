# Hints for Reverse a String

## Hint 1: Bytes or Characters?
`s.len()` counts bytes, not characters. `"héllo".len()` is 6. To work with characters, use `s.chars()`, which yields one `char` (a Unicode scalar value) at a time.

## Hint 2: Iterators Can Run Backwards
`s.chars()` returns an iterator that knows how to walk from either end. Look at what `.rev()` does to it.

## Hint 3: Turning an Iterator into a String
An iterator of `char`s can be collected straight into a `String` with `.collect()`. Because the function's return type is `String`, Rust knows what to collect into without any extra annotation.

## Hint 4: Splitting into Words
`split_whitespace()` splits on any run of whitespace (spaces, tabs, newlines) and skips the empty pieces you'd get from `split(' ')`.

## Hint 5: Putting Words Back Together
Collect the words into a `Vec<&str>` and use `join(" ")` to glue them back with single spaces.

## Hint 6: One-Line Solutions
```rust
pub fn reverse_string(s: &str) -> String {
    s.chars().rev().collect()
}

pub fn reverse_words(s: &str) -> String {
    s.split_whitespace().rev().collect::<Vec<_>>().join(" ")
}
```
