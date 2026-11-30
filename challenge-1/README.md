[View the Scoreboard](SCOREBOARD.md)

# Challenge 1: Sum of Two Numbers

## Problem Statement

Write a function `sum` that takes two integers and returns their sum.

Then write `checked_sum`, which does the same thing but returns `None` when the result doesn't fit in an `i32`. In a debug build Rust panics on integer overflow instead of silently wrapping around, so code that adds untrusted numbers has to decide what overflow should mean. Here it means "no answer".

## Function Signature

```rust
pub fn sum(a: i32, b: i32) -> i32
pub fn checked_sum(a: i32, b: i32) -> Option<i32>
```

## Input Format

- Two integers `a` and `b`.

## Output Format

- `sum`: an integer representing the sum of `a` and `b`.
- `checked_sum`: `Some(a + b)` if the sum fits in an `i32`, otherwise `None`.

## Constraints

- For `sum`: `-10^9 <= a, b <= 10^9`
- For `checked_sum`: `a` and `b` can be any `i32`

## Sample Input and Output

### Sample Input 1

```
sum(2, 3)
```

### Sample Output 1

```
5
```

### Sample Input 2

```
sum(-5, 10)
```

### Sample Output 2

```
5
```

### Sample Input 3

```
checked_sum(i32::MAX, 1)
```

### Sample Output 3

```
None
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 1` from the repository root. It copies the starter code to `challenge-1/submissions/<your-username>/solution.rs`.
- **Implement** `sum` and `checked_sum`.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-1/submissions/<your-username>
cargo test
```

Or from the `challenge-1/` directory:

```bash
./run_tests.sh <your-username>
```
