[View the Scoreboard](SCOREBOARD.md)

# Challenge 24: Longest Increasing Subsequence

## Problem Statement

Given a sequence of numbers, find the longest subsequence whose numbers strictly increase. A subsequence keeps the original order but can skip elements: `[2, 5, 7, 101]` is a subsequence of `[10, 9, 2, 5, 3, 7, 101, 18]`, and that sequence has no longer increasing one.

It's the classic example of a problem with a straightforward dynamic programming solution and a much faster clever one. Write three functions:

1. `lis_length_dp`: the O(n²) dynamic programming solution. For each position, work out the longest increasing subsequence that ends there.
2. `lis_length`: the same answer in O(n log n). For every length, keep the smallest number that can end an increasing subsequence of that length, and find where each new number goes with a binary search.
3. `lis_elements`: the subsequence itself, not just its length, also in O(n log n).

## Function Signatures

```rust
pub fn lis_length_dp(nums: &[i32]) -> usize
pub fn lis_length(nums: &[i32]) -> usize
pub fn lis_elements(nums: &[i32]) -> Vec<i32>
```

## Input Format

- `nums`: the sequence. It can be empty, hold any `i32` values, and contain duplicates.

## Output Format

- `lis_length_dp` and `lis_length`: the length of the longest strictly increasing subsequence.
- `lis_elements`: the numbers of one longest strictly increasing subsequence, in their original order. If there are several, any of them is fine.

## Requirements

1. Strictly increasing means equal numbers don't count: the answer for `[7, 7, 7]` is 1.
2. `lis_length_dp` runs in O(n²). The tests give it 3,000 numbers: a few million steps for O(n²), and far too many for a solution that tries every subsequence.
3. `lis_length` and `lis_elements` run in O(n log n). The tests give them 200,000 numbers and 5 seconds, where O(n²) would take tens of billions of steps. You can use `slice::partition_point` or `slice::binary_search` for the binary search.
4. An empty input has an empty longest subsequence: length 0, and an empty `Vec`.

## Sample Input and Output

### Sample Input 1

```
lis_length_dp(&[10, 9, 2, 5, 3, 7, 101, 18])
```

### Sample Output 1

```
4
```

### Sample Input 2

```
lis_length(&[0, 1, 0, 3, 2, 3])
```

### Sample Output 2

```
4
```

### Sample Input 3

```
lis_elements(&[10, 9, 2, 5, 3, 7, 101, 18])
```

### Sample Output 3

```
[2, 3, 7, 18]
```

`[2, 5, 7, 101]`, `[2, 3, 7, 101]` and `[2, 5, 7, 18]` are also correct.

### Sample Input 4

```
lis_length(&[7, 7, 7, 7, 7, 7, 7])
```

### Sample Output 4

```
1
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 24` from the repository root. It copies the starter code to `challenge-24/submissions/<your-username>/solution.rs`.
- **Implement** the three functions.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-24/submissions/<your-username>
cargo test
```

Or from the `challenge-24/` directory:

```bash
./run_tests.sh <your-username>
```
