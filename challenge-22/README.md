[View the Scoreboard](SCOREBOARD.md)

# Challenge 22: Greedy Coin Change

## Problem Statement

Make change for an amount with as few coins as possible.

The greedy strategy is what a cashier does: take the largest coin that still fits, repeat until the amount is paid. With US coins (`1, 5, 10, 25, 50` cents) that always gives the fewest coins. Implement it twice: once returning only how many coins it took, once returning which coins.

Then answer the question every interviewer asks next: *does greedy always work?* It doesn't. With coins `1, 3, 4`, greedy pays 6 as `4 + 1 + 1`, while `3 + 3` uses one coin fewer. Write `min_coins_exact`, which finds the true minimum for any set of coins, using dynamic programming.

## Function Signature

```rust
pub fn min_coins(amount: u32, coins: &[u32]) -> Option<u32>
pub fn coin_combination(amount: u32, coins: &[u32]) -> Option<BTreeMap<u32, u32>>
pub fn min_coins_exact(amount: u32, coins: &[u32]) -> Option<u32>
```

## Input Format

- `amount`: the amount to pay, in cents.
- `coins`: the available coin values, positive and in any order. There's an unlimited supply of each.

## Output Format

- `min_coins`: how many coins the greedy strategy uses, or `None` if it gets stuck with an amount left that no coin fits.
- `coin_combination`: the coins the greedy strategy uses, as a map from coin value to how many of that coin, or `None` if it gets stuck. Only coins actually used appear in the map. A `BTreeMap` keeps the coins in order, so it prints predictably.
- `min_coins_exact`: the fewest coins that add up to `amount` exactly, or `None` if no combination does.

## Constraints

- `0 <= amount <= 10_000`
- Paying 0 takes 0 coins (and an empty map).

## Sample Input and Output

### Sample Input 1

```
min_coins(87, &[1, 5, 10, 25, 50])
```

### Sample Output 1

```
Some(5)
```

### Sample Input 2

```
coin_combination(87, &[1, 5, 10, 25, 50])
```

### Sample Output 2

```
Some({1: 2, 10: 1, 25: 1, 50: 1})
```

### Sample Input 3

```
min_coins(6, &[1, 3, 4])
min_coins_exact(6, &[1, 3, 4])
```

### Sample Output 3

```
Some(3)
Some(2)
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 22` from the repository root. It copies the starter code to `challenge-22/submissions/<your-username>/solution.rs`.
- **Implement** the three functions.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-22/submissions/<your-username>
cargo test
```

Or from the `challenge-22/` directory:

```bash
./run_tests.sh <your-username>
```
