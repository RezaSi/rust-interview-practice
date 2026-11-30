# Hints for Performance Optimization

## Hint 1: Use the Standard Library's Sort
Slices have `sort` (stable, a merge sort variant) and `sort_unstable` (a pattern-defeating quicksort, usually faster and allocation-free). Both are O(n log n). Copy the input with `to_vec()`, sort the copy, return it.

## Hint 2: Know the Size, Allocate Once
A `String` grows by reallocating when it runs out of room. If you know the final length up front, `String::with_capacity(total)` reserves it in one allocation, and `push_str` then never reallocates. Here the total is the sum of the parts' lengths times `repeat`.

## Hint 3: Fibonacci Without Recursion
Each Fibonacci number only depends on the two before it, so keep two variables and walk forward, adding to a running sum. That's O(n) with no allocations. (There's also a closed form: F(1) + ... + F(n) = F(n + 2) - 1.)

## Hint 4: Compare Without Copying
`slow_find_all` lowercases the whole text just to compare. You can compare byte slices directly: `[u8]::eq_ignore_ascii_case` checks two slices while ignoring ASCII case. `text.as_bytes().windows(n)` gives every window of `n` bytes, with overlaps, without allocating.

## Hint 5: Borrow From the Input
The return type `Vec<(usize, &'a str)>` ties the slices to `text`'s lifetime. Once you know a match starts at `start`, `&text[start..start + pattern.len()]` is the slice to return. No `String` needed.

## Hint 6: The Right Data Structure for "Have I Seen This?"
Checking a `Vec` is O(n) per lookup, a `HashSet` is O(1) on average. `HashSet::insert` returns `true` only when the value is new, so it can drive a `filter` that keeps first occurrences:

```rust
let mut seen = HashSet::new();
text.split_whitespace().filter(|word| seen.insert(*word)).collect()
```

The set stores `&str`s pointing into `text`, so no word is copied.
