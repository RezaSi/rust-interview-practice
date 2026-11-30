[View the Scoreboard](SCOREBOARD.md)

# Challenge 21: Binary Search Implementation

## Problem Statement

Implement binary search: find an item in a sorted slice by repeatedly halving the range you're looking in, instead of checking every element. For a million items that's about 20 comparisons instead of up to a million.

Write three versions:

1. `binary_search`: a loop that returns the index of the target.
2. `binary_search_recursive`: the same thing, written recursively.
3. `find_insert_position`: where the target would go to keep the slice sorted.

All three are generic over `T: Ord`, so they work for numbers, strings, or anything else that can be ordered. That's also how the tests check that your search really is logarithmic: they count the comparisons.

## Function Signature

```rust
pub fn binary_search<T: Ord>(items: &[T], target: &T) -> Option<usize>
pub fn binary_search_recursive<T: Ord>(items: &[T], target: &T) -> Option<usize>
pub fn find_insert_position<T: Ord>(items: &[T], target: &T) -> usize
```

## Input Format

- A slice sorted in ascending order and a target value.

## Output Format

- `binary_search` and `binary_search_recursive`: `Some(index)` if the target is in the slice, otherwise `None`.
- `find_insert_position`: the first index where the target could be inserted while keeping the slice sorted. If the target is already there, that's the index of its first occurrence.

## Requirements

1. Implement the search yourself; don't call `slice::binary_search` or `partition_point`.
2. Each function makes O(log n) comparisons. On a million items, a call may make at most 64.
3. `binary_search_recursive` must call itself.
4. If the target appears several times, `binary_search` and `binary_search_recursive` may return the index of any occurrence.
5. Nothing may panic, including when the target is smaller than every element.

## Sample Input and Output

### Sample Input 1

```
binary_search(&[1, 3, 5, 7, 9], &5)
```

### Sample Output 1

```
Some(2)
```

### Sample Input 2

```
binary_search(&[1, 3, 5, 7, 9], &4)
```

### Sample Output 2

```
None
```

### Sample Input 3

```
find_insert_position(&[2, 4, 6, 8], &5)
```

### Sample Output 3

```
2
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 21` from the repository root. It copies the starter code to `challenge-21/submissions/<your-username>/solution.rs`.
- **Implement** the three functions.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-21/submissions/<your-username>
cargo test
```

Or from the `challenge-21/` directory:

```bash
./run_tests.sh <your-username>
```
