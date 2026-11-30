# Learning Materials for Palindrome Checker

## Filtering Characters

Iterators make text cleanup read like a description of what you want:

```rust
let cleaned: String = "Madam, I'm Adam"
    .chars()
    .filter(|c| c.is_alphanumeric())
    .flat_map(char::to_lowercase)
    .collect();
assert_eq!(cleaned, "madamimadam");
```

`char` has a family of classification methods. The plain ones (`is_alphabetic`, `is_numeric`, `is_alphanumeric`, `is_whitespace`) follow Unicode; the `is_ascii_*` versions only know ASCII. For user-facing text the Unicode ones are usually right.

## Lowercasing Is an Iterator

`char::to_lowercase` returns `ToLowercase`, an iterator, not a `char`. Most characters map to exactly one lowercase character, but not all: `'İ'` (Turkish dotted capital I) becomes two. Using `flat_map(char::to_lowercase)` flattens those iterators into one stream of characters. `to_ascii_lowercase` returns a single `char` but only changes `A` to `Z`.

## Reading From Both Ends

Many iterators implement `DoubleEndedIterator`, which adds `next_back()`. `chars()`, `filter` and `flat_map` all preserve it, so a cleaned-up character stream can be consumed from both ends at once:

```rust
let mut chars = text.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase);
while let (Some(front), Some(back)) = (chars.next(), chars.next_back()) {
    if front != back {
        return false;
    }
}
true
```

This is the classic two-pointer palindrome check without indexes and without allocating a cleaned copy. When one character is left in the middle, `next()` takes it, `next_back()` returns `None`, and the loop ends.

You can't do this with byte indexes on a `str` the way you would in C, because a character can span several bytes. The iterator handles the decoding for you.

## Integer Digits and Overflow

The digits of a number come out with `% 10` and `/ 10`:

```rust
let mut n = 1234;
let mut digits = Vec::new();
while n > 0 {
    digits.push(n % 10); // 4, 3, 2, 1
    n /= 10;
}
```

Reversing a number can produce a value bigger than the type allows: `u64::MAX` reversed doesn't fit in a `u64`. In debug builds Rust panics on overflow; in release builds it silently wraps, which would give a wrong answer. A wider type (`u128`) removes the problem here; `checked_mul` and `checked_add` let you detect it when there's no wider type to use.

## Coming from Go

If you solved this challenge in the Go track:

- **Characters:** Go's `unicode.IsLetter(r) || unicode.IsDigit(r)` is `c.is_alphanumeric()`, and `unicode.ToLower(r)` returns a single rune, while Rust's `to_lowercase` can return several characters.
- **Two pointers:** the Go solution usually converts to `[]rune` and walks indexes inward. Rust can walk the iterator from both ends instead, without the extra slice.
- **Overflow:** the Go track doesn't have the number part, but if you wrote it with `uint64`, reversing `math.MaxUint64` would wrap silently and compare against a garbage value. Rust's debug-mode panic makes you notice the problem in your tests instead of in production.

## Further Reading

- [`char::to_lowercase`](https://doc.rust-lang.org/std/primitive.char.html#method.to_lowercase)
- [`DoubleEndedIterator`](https://doc.rust-lang.org/std/iter/trait.DoubleEndedIterator.html)
- [The Rust Book: Processing a Series of Items with Iterators](https://doc.rust-lang.org/book/ch13-02-iterators.html)
- [The Rust Book: Integer Overflow](https://doc.rust-lang.org/book/ch03-02-data-types.html#integer-overflow)
