# Learning Materials for Regular Expression Text Processor

## The `regex` Crate

Rust's standard library doesn't include regular expressions; the `regex` crate, maintained by the Rust project, is the standard choice. Like Go's `regexp` (both follow Google's RE2), it guarantees that a search runs in time linear in the size of the input. Backtracking engines, used by PCRE, Python and JavaScript, can take exponential time on some pattern and input combinations, a problem known as ReDoS. The price is two missing features: lookaround (`(?=...)`, `(?<=...)`) and backreferences (`\1`). If you need them, the `fancy-regex` crate adds them on top.

```rust
use regex::Regex;

let re = Regex::new(r"^\([0-9]{3}\) [0-9]{3}-[0-9]{4}$").unwrap();
assert!(re.is_match("(555) 123-4567"));
```

## Compile Once

`Regex::new` parses the pattern and builds automata. That's hundreds of allocations, and far slower than running a match. Build each regex once:

```rust
use std::sync::LazyLock;

static PHONE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\([0-9]{3}\) [0-9]{3}-[0-9]{4}$").unwrap());

pub fn is_valid_phone(phone: &str) -> bool {
    PHONE.is_match(phone)
}
```

`LazyLock` (stable since Rust 1.80) runs the closure the first time the static is used, and every later use, on any thread, gets the same `Regex`. A `Regex` is `Send + Sync`, so sharing it is safe. When the pattern isn't known until runtime, for example because it comes from a config file, `OnceLock` is the variant you can initialize from your own code. Clippy has a lint, `regex_creation_in_loops`, for the most obvious version of this mistake.

## Borrowed Results

```rust
pub fn extract_emails(text: &str) -> Vec<&str>
```

With one reference in and references out, lifetime elision ties them together; written out, it's `fn extract_emails<'a>(text: &'a str) -> Vec<&'a str>`. Every returned `&str` points into `text`, so nothing gets copied, and the compiler makes sure `text` outlives the results:

```rust
let emails = {
    let text = String::from("mail me at a@example.com");
    extract_emails(&text)
}; // error[E0597]: `text` does not live long enough
```

`LogEntry<'a>` works the same way: a struct holding borrowed slices needs a lifetime parameter, and `Option<LogEntry<'_>>` says "borrowed from the argument".

## `Cow`: Borrow When You Can

`std::borrow::Cow<'a, str>` ("clone on write") is either `Cow::Borrowed(&'a str)` or `Cow::Owned(String)`. Functions that sometimes have to change their input return it, so the common case where nothing changes doesn't allocate. `Regex::replace_all` works exactly like that:

```rust
let re = Regex::new(r"[0-9]").unwrap();
assert!(matches!(re.replace_all("no digits", "X"), Cow::Borrowed(_)));
assert!(matches!(re.replace_all("4 digits", "X"), Cow::Owned(_)));
```

A `Cow<str>` dereferences to `&str`, compares equal to strings, and becomes a `String` with `into_owned()` when you need one.

## Captures

Parentheses capture the parts of a match. There are several ways to read them:

```rust
let re = Regex::new(r"^([0-9]{4})-([0-9]{2})-([0-9]{2})$").unwrap();
let caps = re.captures("2023-11-15").unwrap();
assert_eq!(&caps[1], "2023"); // panics if the group didn't take part
assert_eq!(caps.get(2).map(|m| m.as_str()), Some("11"));

let (_, [year, month, day]) = caps.extract(); // all groups, as an array
```

Named groups, `(?<year>[0-9]{4})`, are read with `caps.name("year")` or `&caps["year"]`.

## Unicode by Default

The `regex` crate works on `&str`, which is always valid UTF-8, and its character classes follow Unicode unless you turn that off:

- `\d` matches any decimal digit in Unicode: `٣` (Arabic-Indic) and `３` (full-width) as well as `3`. Use `[0-9]` or `(?-u:\d)` for ASCII digits.
- `\w` and `\s` are Unicode-aware the same way. `\w` matches `é` and `ß`.
- `.` matches any character except `\n`; `(?s)` makes it match newlines too.
- `(?i)` makes the rest of the pattern case-insensitive, also following Unicode.

Validation is where this matters: a full-width "phone number" that passes `\d` will make trouble further down the line.

## Anchors

`is_match`, `find` and `captures` look for a match anywhere in the string. For validation, anchor the pattern with `^` and `$` so the whole input has to match. In the `regex` crate, `$` matches only at the very end of the string, not before a final newline the way it does in Python, so `"(555) 123-4567\n"` isn't a valid phone number.

## Knowing When Not to Use a Regex

- **Email addresses:** the full grammar in RFC 5322 allows comments and quoted local parts. A simple pattern like this challenge's is fine for picking addresses out of text, and the only real validation is sending a confirmation email.
- **URLs:** the `url` crate parses them properly, including percent-encoding and relative URLs.
- **Dates and times:** a regex can check the shape, but February 30 has the right shape too. Parse with `chrono` or `jiff`.
- **HTML:** use an HTML parser.
- **Many patterns at once:** `RegexSet` checks one input against many patterns in a single pass, and the `aho-corasick` crate is the fast way to find many plain strings.
- **User input in a pattern:** `regex::escape` turns any string into a pattern that matches it literally.

## Coming from Go

If you solved this challenge in the Go track:

- **Compiling:** Go's package-level `var re = regexp.MustCompile(...)` becomes `static RE: LazyLock<Regex>`. Go runs package initializers at startup; `LazyLock` waits for the first use.
- **`\d`:** in Go, `\d` means ASCII digits only. In Rust's `regex` crate it means any Unicode digit, which makes a direct port of a Go pattern accept more than before.
- **Results:** Go's `FindAllString(text, -1)` returns substrings that share memory with `text`, and Rust's `find_iter` returns `&str` slices that do the same. The difference is that the lifetime in `Vec<&str>` lets the compiler check that `text` outlives the results.
- **Replacing:** Go's `ReplaceAllString` always builds a new string. Rust's `replace_all` returns `Cow`, which stays borrowed when nothing matched.
- **Parsed records:** a `map[string]string` with keys `"date"`, `"time"`, `"level"` and `"message"` becomes a struct with those fields, so a misspelled key is a compile error instead of an empty string, and `nil` becomes `None`.

## Further Reading

- [The `regex` crate documentation](https://docs.rs/regex), including its syntax reference
- [`std::sync::LazyLock`](https://doc.rust-lang.org/std/sync/struct.LazyLock.html) and [`std::borrow::Cow`](https://doc.rust-lang.org/std/borrow/enum.Cow.html)
- [Regular Expression Matching Can Be Simple And Fast](https://swtch.com/~rsc/regexp/regexp1.html), Russ Cox on why automata-based engines avoid exponential blowup
- [The Rust Book: Validating References with Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
