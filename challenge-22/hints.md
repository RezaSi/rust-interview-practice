# Hints for Greedy Coin Change

## Hint 1: Largest Coin First
The coins can arrive in any order, so copy them into a `Vec` and sort it from largest to smallest: `sort_unstable_by(|a, b| b.cmp(a))`.

## Hint 2: Division Does the Counting
You don't need a loop per coin. For each coin, `remaining / coin` is how many of it fit, and `remaining % coin` (or `remaining - coin * count`) is what's left.

## Hint 3: Getting Stuck
After the last coin, anything left over means greedy couldn't pay the amount exactly. `bool::then_some` turns "remaining is zero" into `Some(map)` or `None` in one call.

## Hint 4: One Function Can Use the Other
Once `coin_combination` works, `min_coins` is the sum of its counts: `.map(|used| used.values().sum())`.

## Hint 5: Dynamic Programming, Bottom Up
For the exact version, build a table `best` where `best[v]` is the fewest coins that make the value `v` (`None` if impossible). `best[0]` is `Some(0)`. For every value from 1 to `amount`, try each coin that fits: if `best[v - coin]` is reachable, then `best[v]` could be that plus one coin. Keep the smallest.

```rust
let mut best: Vec<Option<u32>> = vec![None; amount + 1];
best[0] = Some(0);
for value in 1..=amount {
    best[value] = coins
        .iter()
        .map(|&coin| coin as usize)
        .filter(|&coin| coin > 0 && coin <= value)
        .filter_map(|coin| best[value - coin])
        .min()
        .map(|count| count + 1);
}
```
