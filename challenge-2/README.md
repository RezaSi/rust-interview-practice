[View the Scoreboard](SCOREBOARD.md)

# Challenge 2: Reverse a String

## Problem Statement

Write a function `reverse_string` that takes a string and returns it reversed.

Rust strings are UTF-8, so one character can take several bytes: `é` is two, `🦀` is four. Reversing the bytes would tear those characters apart, so reverse the characters instead.

Then write `reverse_words`, which keeps each word as it is but reverses their order. It's the follow-up an interviewer usually asks once the first part works.

## Function Signature

```rust
pub fn reverse_string(s: &str) -> String
pub fn reverse_words(s: &str) -> String
```

## Input Format

- A string slice `s`.

## Output Format

- `reverse_string`: a new `String` with the characters of `s` in reverse order.
- `reverse_words`: a new `String` with the words of `s` in reverse order, separated by single spaces.

## Constraints

- `0 <= s.len() <= 1000` (in bytes)
- `s` can contain any Unicode text: letters from any script, digits, punctuation, emoji.
- For `reverse_words`, words are separated by any whitespace. Leading, trailing and repeated whitespace is dropped, so `"  a   b "` becomes `"b a"`.

## Sample Input and Output

### Sample Input 1

```
reverse_string("hello")
```

### Sample Output 1

```
"olleh"
```

### Sample Input 2

```
reverse_string("Golang Голанг 语言")
```

### Sample Output 2

```
"言语 гналоГ gnaloG"
```

### Sample Input 3

```
reverse_words("  Rust   is fun ")
```

### Sample Output 3

```
"fun is Rust"
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 2` from the repository root. It copies the starter code to `challenge-2/submissions/<your-username>/solution.rs`.
- **Implement** `reverse_string` and `reverse_words`.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-2/submissions/<your-username>
cargo test
```

Or from the `challenge-2/` directory:

```bash
./run_tests.sh <your-username>
```
