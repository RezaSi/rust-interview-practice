# Learning Materials for Longest Increasing Subsequence

## Subsequences

A subsequence keeps the original order but can skip elements. A subarray (or substring) can't skip: it's a contiguous slice. In `[10, 9, 2, 5, 3, 7, 101, 18]`, `[2, 5, 7, 101]` is a subsequence but not a subarray. There are 2ⁿ subsequences of n elements, so trying them all is only possible for tiny inputs; the tests use exactly that as a reference answer for inputs of up to ten numbers.

## The O(n²) Dynamic Programming Solution

The question that makes this a dynamic programming problem is: what's the longest increasing subsequence that *ends* at position `i`? It's `nums[i]` on its own, or `nums[i]` appended to the best subsequence ending at an earlier, smaller number:

```
ending_at[i] = 1 + max(ending_at[j] for j < i where nums[j] < nums[i])
```

For `[10, 9, 2, 5, 3, 7, 101, 18]`:

```
nums:       10   9   2   5   3   7  101  18
ending_at:   1   1   1   2   2   3    4   4
```

The answer is the largest entry, 4. Each entry looks at every earlier one, so it's O(n²) time and O(n) space. In Rust the inner loop is a short iterator chain:

```rust
let longest_before = nums[..i]
    .iter()
    .zip(&ending_at)
    .filter(|&(&earlier, _)| earlier < num)
    .map(|(_, &length)| length)
    .max()
    .unwrap_or(0);
```

## The O(n log n) Solution

Keep `tails`, where `tails[k]` is the smallest number that ends an increasing subsequence of length `k + 1`. For the same input:

```
num    tails afterwards
10     [10]
9      [9]              9 is a better end for length 1 than 10
2      [2]
5      [2, 5]           5 extends the longest
3      [2, 3]
7      [2, 3, 7]
101    [2, 3, 7, 101]
18     [2, 3, 7, 18]    length 4 can end with 18 instead of 101
```

Two facts make this work. `tails` is always strictly increasing: a subsequence of length k + 1 contains one of length k that ends with a smaller number. And replacing a tail with a smaller number never loses anything, because whatever could follow the old tail can follow the new one too. So each number needs one binary search, O(log n), and the whole thing is O(n log n). The method is also called patience sorting, after the card game.

### Binary Search in the Standard Library

```rust
// First index whose tail is >= num: where num goes.
let position = tails.partition_point(|&tail| tail < num);

// The same, since tails has no duplicates.
let (Ok(position) | Err(position)) = tails.binary_search(&num);
```

`partition_point` takes a predicate that's true for a prefix of the slice and false afterwards, and returns the index of the first `false`. `binary_search` returns `Ok(index)` when it finds the value and `Err(insert_position)` when it doesn't; the or-pattern takes the index either way.

## Getting the Elements Back

`tails` isn't a subsequence. For `[3, 4, 5, 1]` it ends as `[1, 4, 5]`, and the 1 comes after the 5. To return real elements, store indexes in `tails`, and record for each position the index that came before it: `tails[position - 1]` at the moment you place it. Those links form chains running backwards through the input, and the chain starting at the last entry of `tails` is a longest increasing subsequence:

```rust
let mut lis: Vec<i32> = std::iter::successors(tails.last().copied(), |&i| previous[i])
    .map(|i| nums[i])
    .collect();
lis.reverse();
```

`successors` starts from the first item and keeps applying the closure until it returns `None`. Storing links as `Option<usize>` instead of using `-1` as "no predecessor" means there's no sentinel to forget about.

## Common Variations

Interviewers like to change the problem slightly once you've solved it:

- **Non-decreasing subsequence:** allow equal numbers by searching with `tail <= num` (the first tail strictly greater than `num`).
- **Longest decreasing subsequence:** run the same algorithm on the reversed input or on the negated numbers (careful: `-i32::MIN` overflows).
- **Fewest deletions to make the input strictly increasing:** `n - lis_length(nums)`.
- **Russian doll envelopes:** sort envelopes by width ascending and, for equal widths, height descending, then find the LIS of the heights.
- **Number of longest increasing subsequences:** extend the O(n²) table with a count of how many subsequences reach each length.

## Comparing the Approaches

| Approach | Time | Space | Gives the elements |
|----------|------|-------|--------------------|
| Try every subsequence | O(2ⁿ × n) | O(n) | yes |
| Dynamic programming | O(n²) | O(n) | yes, with predecessor links |
| Smallest tails + binary search | O(n log n) | O(n) | yes, with indexes and predecessor links |

## Coming from Go

If you solved this challenge in the Go track:

- **Binary search:** Go's `sort.Search(n, func(i int) bool { return tails[i] >= x })` returns the first index where the predicate is true. Rust's `partition_point` returns the first index where it's false, so the predicate flips: `partition_point(|&t| t < x)`. Go's `slices.BinarySearch` returns `(index, found)`; Rust's `binary_search` returns `Result<usize, usize>`.
- **Lengths:** lengths and indexes are `usize` in Rust, so there's no `-1` for "no predecessor". Use `Option<usize>`.
- **Empty input:** Go code often starts with `if len(nums) == 0 { return 0 }`. Here `max()` returns `Option`, and `unwrap_or(0)` covers the empty case without a special branch.
- **Building results:** Go's `append` and Rust's `push` both grow a vector in amortized O(1). Reversing at the end (`lis.reverse()`) is the same in both, but Rust has it built in.

## Further Reading

- [`slice::partition_point`](https://doc.rust-lang.org/std/primitive.slice.html#method.partition_point) and [`slice::binary_search`](https://doc.rust-lang.org/std/primitive.slice.html#method.binary_search)
- [`std::iter::successors`](https://doc.rust-lang.org/std/iter/fn.successors.html)
- [Longest increasing subsequence on Wikipedia](https://en.wikipedia.org/wiki/Longest_increasing_subsequence)
- [Patience sorting on Wikipedia](https://en.wikipedia.org/wiki/Patience_sorting)
