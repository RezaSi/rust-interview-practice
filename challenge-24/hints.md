# Hints for Longest Increasing Subsequence

## Hint 1: What to Store for the O(n²) Version
Keep a table `ending_at`, where `ending_at[i]` is the length of the longest increasing subsequence that ends with `nums[i]`. It's 1 (just `nums[i]`) plus the best `ending_at[j]` over the earlier positions `j` with `nums[j] < nums[i]`.

## Hint 2: The Answer Is the Biggest Entry
The longest subsequence doesn't have to end at the last number: in `[1, 2, 3, 0]` it ends at the 3. Return the maximum of the table, and `0` for an empty input; `Iterator::max` returns an `Option`, which handles that case.

## Hint 3: Smallest Tails
For the O(n log n) version, keep a vector `tails`, where `tails[k]` is the smallest number that ends any increasing subsequence of length `k + 1` seen so far. A small tail is better than a big one, because more numbers can follow it. `tails` is always strictly increasing, so you can binary search it. For each number:

- If it's bigger than every tail, it extends the longest subsequence: push it.
- Otherwise, it replaces the first tail that's greater than or equal to it.

The answer is `tails.len()`.

## Hint 4: Lower Bound, Not Upper Bound
`tails.partition_point(|&tail| tail < num)` returns the index of the first tail that is greater than or equal to `num`. Using `tail <= num` instead gives the first tail strictly greater than `num`, which lets equal numbers extend a subsequence and turns `[7, 7, 7]` into 3.

## Hint 5: `tails` Isn't the Subsequence
For `[3, 4, 5, 1]`, `tails` ends up as `[1, 4, 5]`, but the 1 comes after the 5 in the input. To get real elements, store indexes in `tails` instead of values, and remember for every position the index of the number before it, which is whatever `tails[position - 1]` held when you placed it. The last entry of `tails` is the end of a longest subsequence; follow the links back from there.

## Hint 6: Following the Links
`std::iter::successors` walks a chain like this one for you:

```rust
let mut lis: Vec<i32> = std::iter::successors(tails.last().copied(), |&i| previous[i])
    .map(|i| nums[i])
    .collect();
lis.reverse();
```
