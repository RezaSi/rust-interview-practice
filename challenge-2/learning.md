# Learning Materials for Reverse a String

## `String` and `&str`

Rust has two main string types:

- `String` is an owned, growable buffer. You create one when you build new text.
- `&str` is a borrowed view into text that lives somewhere else: a string literal, part of a `String`, or a whole `String`.

That's why this challenge's functions take `&str` and return `String`. They only need to read the input, and they produce new text that the caller will own:

```rust
fn shout(s: &str) -> String {
    s.to_uppercase()
}

let owned = String::from("hi");
shout(&owned);   // a &String turns into a &str automatically
shout("hello");  // string literals are already &str
```

Taking `&str` instead of `&String` lets callers pass either kind without converting.

## Strings Are UTF-8

Every Rust string is valid UTF-8, and UTF-8 uses one to four bytes per character. That has consequences:

| Text | `len()` (bytes) | `chars().count()` |
|------|-----------------|-------------------|
| `"hello"` | 5 | 5 |
| `"héllo"` | 6 | 5 |
| `"🦀"` | 4 | 1 |
| `"语言"` | 6 | 2 |

Because a byte position can land in the middle of a character, Rust doesn't let you index a string with a number:

```rust
let s = "héllo";
// let c = s[1];   // error[E0277]: the type `str` cannot be indexed by `{integer}`
let slice = &s[0..1]; // "h", byte ranges are allowed...
// &s[0..2]        // ...but this panics: byte index 2 is inside 'é'
```

To work with characters, ask for them explicitly:

```rust
for c in "héllo".chars() {
    print!("[{c}]"); // [h][é][l][l][o]
}
```

`s.bytes()` gives you the raw bytes when that's what you want, for example when parsing ASCII protocols.

## Iterators That Run Backwards

`chars()` returns an iterator, and like most iterators over sequences it implements `DoubleEndedIterator`, so it can be consumed from the back. `rev()` flips its direction without allocating anything:

```rust
let last_three: String = "iterator".chars().rev().take(3).collect();
assert_eq!(last_three, "rot");
```

`collect()` turns an iterator into a collection. Which collection is decided by the type you ask for: an iterator of `char` can become a `String`, a `Vec<char>`, a `HashSet<char>` and so on.

You could also do it the classic way, which is closer to what you'd write in C or Go:

```rust
let mut chars: Vec<char> = s.chars().collect();
chars.reverse();
let reversed: String = chars.into_iter().collect();
```

It works, but it allocates a `Vec<char>` (four bytes per character) that the iterator version doesn't need.

## Words

`split_whitespace()` splits on any amount of whitespace, including tabs and newlines, and never yields empty strings:

```rust
let words: Vec<&str> = "  one\ttwo   three ".split_whitespace().collect();
assert_eq!(words, ["one", "two", "three"]);
```

The pieces are `&str` slices pointing into the original string; nothing is copied until you `join` them into a new `String`.

## When Characters Aren't Enough

A `char` is a Unicode scalar value, which isn't always what a person sees as one character. `"é"` can be written as one scalar (`\u{e9}`) or as `e` followed by a combining accent (`e\u{301}`). Reversing the second form by `char` moves the accent onto the wrong letter. Flags and many emoji are also built from several scalars.

What people perceive as a character is a *grapheme cluster*. The standard library doesn't split strings into graphemes; the [`unicode-segmentation`](https://docs.rs/unicode-segmentation) crate does:

```rust
use unicode_segmentation::UnicodeSegmentation;

let reversed: String = s.graphemes(true).rev().collect();
```

For this challenge reversing by `char` is enough, but it's worth knowing where that stops being correct.

## Coming from Go

If you solved this challenge in the Go track:

- **Byte length:** `len(s)` in Go and `s.len()` in Rust both count bytes.
- **Runes vs chars:** Go's `[]rune(s)` copies the string into a slice of code points; Rust's `s.chars()` walks the code points lazily, so you can reverse without building a slice at all. `for _, r := range s` in Go is `for c in s.chars()` in Rust.
- **Validity:** a Go `string` can hold invalid UTF-8. A Rust `String` can't; arbitrary bytes go in a `Vec<u8>` instead. That's why Rust can hand you `char`s without checking each time.
- **Words:** `strings.Fields(s)` is `s.split_whitespace()`, and `strings.Join(words, " ")` is `words.join(" ")`. Go 1.21 added `slices.Reverse`; in Rust you'd reach for `.rev()` on the iterator or `.reverse()` on a `Vec`.

## Further Reading

- [The Rust Book: Storing UTF-8 Encoded Text with Strings](https://doc.rust-lang.org/book/ch08-02-strings.html)
- [`str::chars`](https://doc.rust-lang.org/std/primitive.str.html#method.chars) and [`str::split_whitespace`](https://doc.rust-lang.org/std/primitive.str.html#method.split_whitespace)
- [`DoubleEndedIterator`](https://doc.rust-lang.org/std/iter/trait.DoubleEndedIterator.html)
- [The `unicode-segmentation` crate](https://docs.rs/unicode-segmentation)
