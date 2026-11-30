use std::collections::BTreeMap;

/// How many coins the greedy strategy (always take the largest coin that
/// fits) needs for `amount`, or `None` if it can't reach it exactly.
pub fn min_coins(amount: u32, coins: &[u32]) -> Option<u32> {
    coin_combination(amount, coins).map(|used| used.values().sum())
}

/// Which coins the greedy strategy uses, as coin value to count, or `None`
/// if it can't reach `amount` exactly.
pub fn coin_combination(amount: u32, coins: &[u32]) -> Option<BTreeMap<u32, u32>> {
    let mut largest_first: Vec<u32> = coins.iter().copied().filter(|&c| c > 0).collect();
    largest_first.sort_unstable_by(|a, b| b.cmp(a));
    largest_first.dedup();

    let mut remaining = amount;
    let mut used = BTreeMap::new();
    for coin in largest_first {
        let count = remaining / coin;
        if count > 0 {
            used.insert(coin, count);
            remaining -= coin * count;
        }
    }
    (remaining == 0).then_some(used)
}

/// The true minimum number of coins for `amount`, whatever the coin values,
/// or `None` if no combination adds up to it.
pub fn min_coins_exact(amount: u32, coins: &[u32]) -> Option<u32> {
    // best[v] is the fewest coins that add up to v, if any combination does.
    let amount = amount as usize;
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
    best[amount]
}
