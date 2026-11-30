# Hints for Binary Search Implementation

## Hint 1: Keep a Range
Keep two indexes, `low` and `high`, describing the part of the slice that could still contain the target. Look at the middle element, compare it with the target, and throw away the half that can't contain it.

## Hint 2: Half-Open Ranges Avoid Underflow
With `usize` indexes, the classic `high = mid - 1` panics when `mid` is 0. Use a half-open range instead: `low` is included, `high` is not. Start with `(0, items.len())`, loop while `low < high`, and set `high = mid` (not `mid - 1`) when the target is smaller.

## Hint 3: One Comparison per Step
`Ord::cmp` returns an `Ordering` (`Less`, `Equal` or `Greater`), so a single `match items[mid].cmp(target)` decides what to do. Computing `mid` as `low + (high - low) / 2` is a good habit: it can't overflow even when `low + high` would.

## Hint 4: Recursion on Sub-Slices
The recursive version doesn't need `low` and `high` parameters. Slices can be split: search `&items[..mid]` or `&items[mid + 1..]`. Indexes found in the right half are relative to that sub-slice, so add `mid + 1` to them (`Option::map` is handy here).

## Hint 5: Insert Position
`find_insert_position` is binary search that never stops early. Move `low` past every element that's smaller than the target, keep `high` on elements that are greater or equal, and when the range is empty, `low` is the answer.

```rust
if items[mid] < *target {
    low = mid + 1;
} else {
    high = mid;
}
```
