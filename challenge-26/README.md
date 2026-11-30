[View the Scoreboard](SCOREBOARD.md)

# Challenge 26: Regular Expression Text Processor

## Problem Statement

Build a small text-processing toolkit with the `regex` crate: pull email addresses and URLs out of text, validate a phone number, mask a credit card number, and split log lines into their parts.

Regular expressions are everywhere in log processing, input validation and data cleanup, and they're easy to get subtly wrong: a missing anchor, a character class that's too wide, a pattern compiled again on every call. The tests check for each of those.

## Types and Function Signatures

```rust
pub struct LogEntry<'a> {
    pub date: &'a str,
    pub time: &'a str,
    pub level: &'a str,
    pub message: &'a str,
}

pub fn extract_emails(text: &str) -> Vec<&str>
pub fn is_valid_phone(phone: &str) -> bool
pub fn mask_credit_card(card_number: &str) -> Cow<'_, str>
pub fn parse_log_entry(line: &str) -> Option<LogEntry<'_>>
pub fn extract_urls(text: &str) -> Vec<&str>
```

The `&str`s these functions return are slices of their input, not copies.

## What Each Function Does

### `extract_emails`

Every email address in `text`, in order, repeats included. An address is a local part made of letters, digits and `._%+-`, then `@`, then a domain: labels of letters, digits and hyphens separated by single dots, ending with a top-level domain of at least two letters. Punctuation around an address, like a comma or a full stop after it, isn't part of it.

### `is_valid_phone`

Whether the whole string is a phone number written exactly like `(555) 123-4567`: three digits in parentheses, a space, three digits, a hyphen, four digits. Nothing may come before or after it, and only the ASCII digits 0 to 9 count.

### `mask_credit_card`

The card number with every digit except the last four replaced by `X`. Separators such as `-` and spaces stay where they are. When there's nothing to mask (four digits or fewer), return the input as `Cow::Borrowed`, without allocating.

### `parse_log_entry`

Splits a line in the format `YYYY-MM-DD HH:MM:SS LEVEL message` into a `LogEntry`, or returns `None` if the line isn't in that format. The date and time are ASCII digits in exactly that shape (you don't have to check that the month is between 1 and 12), the level is one or more capital letters, single spaces separate the parts, and the message is the rest of the line and can't be empty.

### `extract_urls`

Every `http://` and `https://` URL in `text`, in order. A URL ends at whitespace, a quote (`"` or `'`), an angle bracket, a parenthesis or a square bracket. Punctuation at its very end (`.,;:!?`) belongs to the sentence around it, not to the URL.

## Requirements

1. Use the `regex` crate. It's already a dependency in `Cargo.toml`.
2. Compile each regex once and reuse it. Compiling allocates hundreds of times and takes far longer than a match does; the tests count allocations to check.
3. In the `regex` crate, `\d` matches any Unicode digit, `٣` and `３` included. Where the rules above say ASCII digits, write `[0-9]`.

## Sample Input and Output

### Sample Input 1

```
extract_emails("Contact us at support@example.com or sales@company.co.uk for more info.")
```

### Sample Output 1

```
["support@example.com", "sales@company.co.uk"]
```

### Sample Input 2

```
is_valid_phone("(555) 123-4567")
is_valid_phone("555-123-4567")
```

### Sample Output 2

```
true
false
```

### Sample Input 3

```
mask_credit_card("1234-5678-9012-3456")
```

### Sample Output 3

```
"XXXX-XXXX-XXXX-3456"
```

### Sample Input 4

```
parse_log_entry("2023-11-15 14:23:45 INFO Server started on port 8080")
```

### Sample Output 4

```
Some(LogEntry { date: "2023-11-15", time: "14:23:45", level: "INFO", message: "Server started on port 8080" })
```

### Sample Input 5

```
extract_urls("Visit https://golang.org and http://example.com/page?q=123 for more information.")
```

### Sample Output 5

```
["https://golang.org", "http://example.com/page?q=123"]
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 26` from the repository root. It copies the starter code to `challenge-26/submissions/<your-username>/solution.rs`.
- **Implement** the five functions.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-26/submissions/<your-username>
cargo test
```

Or from the `challenge-26/` directory:

```bash
./run_tests.sh <your-username>
```
