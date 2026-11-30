# Learning Materials for Binary Search Implementation

## How Binary Search Works

Binary search finds a value in sorted data by halving the search range at every step:

```
items:  [1, 3, 5, 7, 9, 11, 13]   target: 11
step 1: middle is 7  -> 11 is bigger, keep the right half  [9, 11, 13]
step 2: middle is 11 -> found
```

Each step halves the range, so n items take about log₂(n) steps: 20 for a million, 30 for a billion. The catch is that the data must be sorted; searching unsorted data this way gives wrong answers silently.

## Half-Open Ranges

Most off-by-one bugs in binary search come from mixing inclusive and exclusive bounds. Rust's ranges, like `0..len`, are half-open: the start is included and the end is not. Using the same convention for `low..high` keeps every update simple and correct:

```rust
let (mut low, mut high) = (0, items.len()); // [low, high)
while low < high {                          // empty when low == high
    let mid = low + (high - low) / 2;
    match items[mid].cmp(target) {
        Ordering::Less => low = mid + 1,    // mid is too small, exclude it
        Ordering::Greater => high = mid,    // mid is too big; high is exclusive anyway
        Ordering::Equal => return Some(mid),
    }
}
```

With an inclusive `high`, you'd write `high = mid - 1`, which underflows (and panics in debug builds) when `mid` is 0 and `high` is a `usize`. In Go or C the same code silently wraps or goes negative.

`low + (high - low) / 2` instead of `(low + high) / 2` avoids overflowing the addition on huge slices. It was a real bug in Java's standard library for years.

## Generics with `Ord`

```rust
pub fn binary_search<T: Ord>(items: &[T], target: &T) -> Option<usize>
```

`T: Ord` says "any type with a total order". Integers, strings, chars, tuples and anything that derives `Ord` qualify. The compiler generates a specialized version for each type you call it with, so the generic version is as fast as one written for `i32`.

The tests use this to count comparisons: they call your function with a type whose `cmp` and `eq` increment a counter. A linear scan makes a million comparisons on a million items; binary search makes about twenty.

## Recursion on Slices

Slicing is free (a pointer and a length), so recursion can pass sub-slices instead of index pairs:

```rust
fn contains<T: Ord>(items: &[T], target: &T) -> bool {
    if items.is_empty() {
        return false;
    }
    let mid = items.len() / 2;
    match items[mid].cmp(target) {
        Ordering::Equal => true,
        Ordering::Greater => contains(&items[..mid], target),
        Ordering::Less => contains(&items[mid + 1..], target),
    }
}
```

The recursion depth is only log₂(n), so there's no risk of a stack overflow. Rust doesn't guarantee tail-call optimization, so for unbounded recursion a loop is the safer choice.

## The Standard Library Versions

Once yours works, compare it with what slices already offer:

- `items.binary_search(&target)` returns `Result<usize, usize>`: `Ok(index)` if found, `Err(insert_position)` if not.
- `items.partition_point(|x| x < &target)` returns the first index where the predicate turns false, which is exactly the insert position.
- `BTreeMap` and `BTreeSet` keep data sorted for you if you need to search and insert repeatedly.

## Coming from Go

If you solved this challenge in the Go track:

- **Not found:** Go returns `-1`. Rust returns `Option<usize>`: indexes are `usize` and can't be negative, and `None` can't be used as an index by accident.
- **Ranges:** Go code often uses an inclusive `right := len(arr) - 1` with `int`, where `mid - 1 = -1` is harmless. With `usize` it underflows, which is why half-open ranges are the idiomatic choice in Rust.
- **Recursion signature:** Go's `BinarySearchRecursive(arr, target, left, right)` passes indexes; Rust's slices make the extra parameters unnecessary.
- **Library:** Go's `sort.Search(n, func(i int) bool)` is Rust's `partition_point`; Go 1.21's `slices.BinarySearch` is Rust's `binary_search`.

## Further Reading

- [`slice::binary_search`](https://doc.rust-lang.org/std/primitive.slice.html#method.binary_search) and [`slice::partition_point`](https://doc.rust-lang.org/std/primitive.slice.html#method.partition_point)
- [`std::cmp::Ord`](https://doc.rust-lang.org/std/cmp/trait.Ord.html) and [`Ordering`](https://doc.rust-lang.org/std/cmp/enum.Ordering.html)
- [The Rust Book: Generic Data Types](https://doc.rust-lang.org/book/ch10-01-syntax.html)
- [Extra, Extra - Read All About It: Nearly All Binary Searches and Mergesorts are Broken](https://research.google/blog/extra-extra-read-all-about-it-nearly-all-binary-searches-and-mergesorts-are-broken/) (the overflow bug)
