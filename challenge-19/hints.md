# Hints for Slice Operations

## Hint 1: Iterators Do Most of the Work
`numbers.iter()` yields `&i32`. Adding `.copied()` turns those into plain `i32` values, which is handy for a `Copy` type like `i32`. Iterators already have `max`, `rev` and `filter`.

## Hint 2: `max` Already Returns an `Option`
`Iterator::max` returns `None` for an empty iterator, which is exactly what `find_max` promises.

## Hint 3: Remembering What You've Seen
To drop duplicates while keeping the order, keep a `HashSet` of numbers you've already seen. `HashSet::insert` returns `true` when the value is new, so it can decide what a `filter` keeps. (`Vec::dedup` only removes *adjacent* duplicates.)

## Hint 4: Even Numbers and the Remainder
In Rust (and Go), `-3 % 2` is `-1`, not `1`. A check like `n % 2 != 1` therefore treats `-3` as even. Test for evenness with `n % 2 == 0`.

## Hint 5: Swapping in Place
To reverse in place, swap the first and last element, then the second and second-to-last, and so on until you reach the middle. `slice.swap(i, j)` does the swap. (The standard library also has `slice.reverse()`, which you can compare against once yours works.)

```rust
let len = numbers.len();
for i in 0..len / 2 {
    numbers.swap(i, len - 1 - i);
}
```
