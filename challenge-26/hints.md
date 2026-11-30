# Hints for Regular Expression Text Processor

## Hint 1: Compile Once With `LazyLock`
A `static` needs a value the compiler can build, and `Regex::new` runs at runtime. `std::sync::LazyLock` bridges the two: it runs its closure the first time the static is used and shares the result from then on, across threads too.

```rust
use std::sync::LazyLock;
use regex::Regex;

static PHONE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"...").unwrap());
```

`unwrap` is fine here. The pattern is a constant, so if it's invalid, that's a bug you'll see the first time a test runs.

## Hint 2: Raw Strings
Write patterns as raw strings, `r"\(\d\)"`, so backslashes don't need doubling. If the pattern contains a `"`, add hashes: `r#"["']"#`.

## Hint 3: Anchor Validations
`is_match` succeeds if the pattern matches anywhere in the string, so `"(555) 123-45678"` contains a perfectly good phone number. `^` at the start and `$` at the end make the whole string match.

## Hint 4: Matches Are Slices of the Input
`find_iter` yields every match in order, and `Match::as_str` is the matched part of the input, with the input's lifetime:

```rust
EMAIL.find_iter(text).map(|m| m.as_str()).collect()
```

## Hint 5: Capture Groups Into Variables
`captures` returns `Option<Captures>`, and `Captures::extract` turns a fixed number of groups into an array of `&str`:

```rust
let (_whole, [date, time, level, message]) = LOG_LINE.captures(line)?.extract();
```

The `?` returns `None` from your function when the line doesn't match.

## Hint 6: Masking
Count the digits first. `Regex::replacen(text, limit, "X")` replaces the first `limit` matches, so `limit = digits - 4` masks the right ones. One catch: a limit of 0 means "replace them all", so handle "nothing to mask" yourself, and return `Cow::Borrowed(card_number)` for it.

## Hint 7: Where a URL Ends
Describe the URL with two character classes: one for the characters it may contain, `[^\s"'<>()\[\]]*`, and one for its last character, which also excludes `.,;:!?`. The regex engine then picks the longest match that ends on an allowed character.
