[View the Scoreboard](SCOREBOARD.md)

# Challenge 19: Slice Operations

## Problem Statement

Write five small functions on slices of integers. Four of them read a borrowed slice (`&[i32]`) and return something new; the fifth changes a mutable slice (`&mut [i32]`) in place. Knowing which one a function needs is the point of this challenge.

1. `find_max`: the largest number.
2. `remove_duplicates`: the numbers without repeats, in their original order.
3. `reverse_slice`: a reversed copy.
4. `reverse_in_place`: reverse the numbers where they are, without allocating.
5. `filter_even`: only the even numbers.

## Function Signatures

```rust
pub fn find_max(numbers: &[i32]) -> Option<i32>
pub fn remove_duplicates(numbers: &[i32]) -> Vec<i32>
pub fn reverse_slice(numbers: &[i32]) -> Vec<i32>
pub fn reverse_in_place(numbers: &mut [i32])
pub fn filter_even(numbers: &[i32]) -> Vec<i32>
```

## Input Format

- A slice of `i32`. A `&[i32]` can be borrowed from a `Vec`, an array, or part of either.

## Output Format

- `find_max`: `Some(largest)`, or `None` for an empty slice. (The Go version returns `0`, which is also what `[-5, 0]` returns.)
- `remove_duplicates`, `reverse_slice`, `filter_even`: a new `Vec<i32>`.
- `reverse_in_place`: nothing; the slice itself is changed.

## Requirements

1. `remove_duplicates` keeps the first occurrence of each number, in the original order.
2. `filter_even` keeps the original order. Zero and negative even numbers count as even.
3. `reverse_in_place` must not allocate. It should work on any mutable slice, including part of a larger one (`&mut numbers[1..4]`).
4. None of the other functions may change their input.

## Sample Input and Output

### Sample Input 1

```
find_max(&[3, 1, 4, 1, 5, 9, 2, 6])
```

### Sample Output 1

```
Some(9)
```

### Sample Input 2

```
remove_duplicates(&[3, 1, 4, 1, 5, 9, 2, 6])
```

### Sample Output 2

```
[3, 1, 4, 5, 9, 2, 6]
```

### Sample Input 3

```
let mut numbers = [1, 2, 3, 4, 5, 6];
reverse_in_place(&mut numbers[1..4]);
numbers
```

### Sample Output 3

```
[1, 4, 3, 2, 5, 6]
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 19` from the repository root. It copies the starter code to `challenge-19/submissions/<your-username>/solution.rs`.
- **Implement** the five functions.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-19/submissions/<your-username>
cargo test
```

Or from the `challenge-19/` directory:

```bash
./run_tests.sh <your-username>
```
