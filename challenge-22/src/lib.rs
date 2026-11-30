use std::collections::BTreeMap;

/// How many coins the greedy strategy (always take the largest coin that
/// fits) needs for `amount`, or `None` if it can't reach it exactly.
pub fn min_coins(amount: u32, coins: &[u32]) -> Option<u32> {
    todo!("count the coins for {amount} using {coins:?}")
}

/// Which coins the greedy strategy uses, as coin value to count, or `None`
/// if it can't reach `amount` exactly.
pub fn coin_combination(amount: u32, coins: &[u32]) -> Option<BTreeMap<u32, u32>> {
    todo!("pick the coins for {amount} from {coins:?}")
}

/// The true minimum number of coins for `amount`, whatever the coin values,
/// or `None` if no combination adds up to it.
pub fn min_coins_exact(amount: u32, coins: &[u32]) -> Option<u32> {
    todo!("find the fewest coins for {amount} from {coins:?}")
}
