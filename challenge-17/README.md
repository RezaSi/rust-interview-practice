[View the Scoreboard](SCOREBOARD.md)

# Challenge 17: Palindrome Checker

## Problem Statement

Write a function `is_palindrome` that checks whether a string is a palindrome: a word, phrase or number that reads the same forwards and backwards once you ignore spaces, punctuation and capitalization.

Then write `is_number_palindrome`, which asks the same question about the digits of a number. Try it without converting the number to a string. There's a trap waiting at the top of the `u64` range.

## Function Signature

```rust
pub fn is_palindrome(s: &str) -> bool
pub fn is_number_palindrome(n: u64) -> bool
```

## Input Format

- `is_palindrome`: any string, including letters from any language, digits, spaces, punctuation and emoji.
- `is_number_palindrome`: any `u64`.

## Output Format

- `true` if the input is a palindrome, `false` otherwise.

## Requirements

1. `is_palindrome` is case-insensitive for every alphabet, not just ASCII (`Été` is a palindrome).
2. Only letters and digits count (`char::is_alphanumeric`); everything else is ignored. A string with no letters or digits left is a palindrome.
3. `is_number_palindrome` must work for every `u64`, including `u64::MAX`, without panicking.

## Sample Input and Output

### Sample Input 1

```
is_palindrome("A man, a plan, a canal: Panama")
```

### Sample Output 1

```
true
```

### Sample Input 2

```
is_palindrome("hello")
```

### Sample Output 2

```
false
```

### Sample Input 3

```
is_number_palindrome(1221)
```

### Sample Output 3

```
true
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 17` from the repository root. It copies the starter code to `challenge-17/submissions/<your-username>/solution.rs`.
- **Implement** `is_palindrome` and `is_number_palindrome`.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-17/submissions/<your-username>
cargo test
```

Or from the `challenge-17/` directory:

```bash
./run_tests.sh <your-username>
```
