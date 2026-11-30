# Hints for Polymorphic Shape Calculator

## Hint 1: One Validation Helper
All three constructors check lengths the same way. A helper like `fn length(name: &'static str, value: f64) -> Result<f64, ShapeError>` lets you write `width: length("width", width)?` inside the struct literal.

## Hint 2: The NaN Trap
`NaN` compares as false with everything, so `value <= 0.0` is false for `NaN` and it would slip through a check like `if value <= 0.0 { return Err(..) }`. Write the condition the other way around, "accept only if `value.is_finite() && value > 0.0`", and `NaN` and infinity are both rejected.

## Hint 3: Display
Implementing `fmt::Display` means writing `fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result`, usually with a single `write!(f, "...", ...)`. Plain `{}` prints `5.0_f64` as `5`; `{:.2}` prints two decimals.

## Hint 4: Summing Over Trait Objects
`shapes.iter()` yields `&Box<dyn Shape>`, and method calls see through the box: `shape.area()` just works. `.map(|s| s.area()).sum()` adds them up.

## Hint 5: Comparing Floats
`f64` isn't `Ord`, because `NaN` has no place in an ordering, so `sort` and `max` don't accept it directly. `f64::total_cmp` gives a total order you can use in `sort_by`, `max_by` and `min_by`.

## Hint 6: Borrowing Out of a Box
`Box::as_ref` (or `&**shape`) turns a `&Box<dyn Shape>` into a `&dyn Shape`. That's how `largest` and `sorted_by_area` return references into the input without cloning anything.

## Hint 7: Ties
`Iterator::max_by` returns the *last* of several equal maximums, but `min_by` returns the *first* minimum. Comparing areas in reverse inside `min_by` gives you the first largest. Similarly, `sort_by` is stable, so sort descending by reversing the comparison, not by reversing an ascending result:

```rust
sorted.sort_by(|a, b| match order {
    SortOrder::Ascending => a.area().total_cmp(&b.area()),
    SortOrder::Descending => b.area().total_cmp(&a.area()),
});
```
