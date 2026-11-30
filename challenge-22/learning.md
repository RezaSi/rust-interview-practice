# Learning Materials for Greedy Coin Change

## Greedy Algorithms

A greedy algorithm makes the choice that looks best right now and never revisits it. It's simple and fast, and for some problems it's provably optimal. For others it's quietly wrong.

Coin change shows both. With US coins, taking the largest coin that fits always gives the fewest coins; coin systems with that property are called *canonical*. With coins `1, 3, 4` and amount 6, greedy takes 4 first and then needs two 1s (three coins), while `3 + 3` needs two. And with coins `3, 4` it's worse: greedy takes 4, is left with 2, and fails completely, although `3 + 3` works.

Whenever a greedy solution comes up in an interview, the next question is "how do you know it's optimal?" Have a counterexample ready, or a proof.

## Dynamic Programming

Dynamic programming solves a problem by building up solutions to smaller versions of it. For coin change, the fewest coins for a value `v` is one coin plus the fewest coins for `v - coin`, for whichever coin makes that smallest:

```
best[0] = 0
best[v] = 1 + min(best[v - coin] for each coin <= v)
```

Filling the table from 0 upwards means every value you need is already computed. The cost is O(amount × number of coins) time and O(amount) space, which is fine for amounts in the thousands. Storing `Option<u32>` in the table handles values that can't be made at all without a magic "infinity" value.

## `Option` in Iterator Chains

A few methods make `Option`-heavy code read cleanly:

```rust
let best = candidates
    .filter_map(|c| table[c])  // drop the Nones, unwrap the Somes
    .min()                     // Option<u32>: None if nothing was left
    .map(|n| n + 1);           // add one, still inside the Option

let result = (remaining == 0).then_some(used); // bool -> Option
```

`then_some` evaluates its argument eagerly; `then(|| ...)` takes a closure for when building the value is expensive.

## `BTreeMap` vs `HashMap`

`BTreeMap` keeps its keys sorted, so `{1: 2, 10: 1, 25: 1}` always prints and iterates in the same order. That's useful for output people read and for tests. `HashMap` is a little faster but iterates in random order. With a handful of coins the difference in speed doesn't matter; predictable output does.

## Coming from Go

If you solved this challenge in the Go track:

- **Failure:** Go returns `-1` and an empty map when greedy gets stuck. `Option` makes "no answer" impossible to mistake for an answer, and an empty map is still available to mean "zero coins".
- **Map order:** printing a Go `map[int]int` gives keys in random order (though `fmt` sorts them for display). `BTreeMap` is ordered everywhere, including in iteration.
- **Input order:** the Go version assumes the denominations are sorted. Sorting a copy costs almost nothing and removes an assumption callers can get wrong.
- **DP tables:** Go code often uses `math.MaxInt32` as "infinity" in the table, and then has to guard against overflow when adding 1. `Option<u32>` avoids both.

## Further Reading

- [The Rust Book: The `Option` Enum](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html#the-option-enum-and-its-advantages-over-null-values)
- [`Iterator::filter_map`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.filter_map) and [`bool::then_some`](https://doc.rust-lang.org/std/primitive.bool.html#method.then_some)
- [`std::collections::BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html)
- [Change-making problem on Wikipedia](https://en.wikipedia.org/wiki/Change-making_problem), including when greedy is optimal
