use std::collections::BTreeMap;

use challenge_22::{coin_combination, min_coins, min_coins_exact};

const US_COINS: [u32; 5] = [1, 5, 10, 25, 50];

fn combination(pairs: &[(u32, u32)]) -> BTreeMap<u32, u32> {
    pairs.iter().copied().collect()
}

#[test]
fn zero_needs_no_coins() {
    assert_eq!(min_coins(0, &US_COINS), Some(0));
    assert_eq!(coin_combination(0, &US_COINS), Some(BTreeMap::new()));
    assert_eq!(min_coins_exact(0, &US_COINS), Some(0));
}

#[test]
fn greedy_counts() {
    assert_eq!(min_coins(4, &US_COINS), Some(4));
    assert_eq!(min_coins(5, &US_COINS), Some(1));
    assert_eq!(min_coins(11, &US_COINS), Some(2));
    assert_eq!(min_coins(42, &US_COINS), Some(5));
    assert_eq!(min_coins(87, &US_COINS), Some(5));
    assert_eq!(min_coins(99, &US_COINS), Some(8));
    assert_eq!(min_coins(30, &[1, 5, 10]), Some(3));
    assert_eq!(min_coins(63, &[1, 5, 10, 25]), Some(6));
}

#[test]
fn greedy_combinations() {
    assert_eq!(coin_combination(4, &US_COINS), Some(combination(&[(1, 4)])));
    assert_eq!(
        coin_combination(11, &US_COINS),
        Some(combination(&[(1, 1), (10, 1)]))
    );
    assert_eq!(
        coin_combination(87, &US_COINS),
        Some(combination(&[(1, 2), (10, 1), (25, 1), (50, 1)]))
    );
    assert_eq!(
        coin_combination(99, &US_COINS),
        Some(combination(&[(1, 4), (10, 2), (25, 1), (50, 1)]))
    );
    assert_eq!(
        coin_combination(30, &[1, 6, 10]),
        Some(combination(&[(10, 3)]))
    );
}

#[test]
fn an_unreachable_amount_is_none() {
    assert_eq!(min_coins(3, &[5, 10, 25]), None);
    assert_eq!(coin_combination(3, &[5, 10, 25]), None);
    assert_eq!(min_coins(7, &[]), None);
}

#[test]
fn coins_can_come_in_any_order() {
    assert_eq!(min_coins(41, &[25, 1, 10, 5]), Some(4));
    assert_eq!(
        coin_combination(41, &[10, 1, 25, 5]),
        Some(combination(&[(1, 1), (5, 1), (10, 1), (25, 1)]))
    );
}

#[test]
fn combinations_add_up_and_match_the_count() {
    for amount in 0..=300 {
        let used = coin_combination(amount, &US_COINS).expect("US coins can make any amount");
        let total: u32 = used.iter().map(|(coin, count)| coin * count).sum();
        let count: u32 = used.values().sum();
        assert_eq!(total, amount, "coins for {amount}");
        assert_eq!(
            Some(count),
            min_coins(amount, &US_COINS),
            "count for {amount}"
        );
        assert!(used.values().all(|&n| n > 0), "no zero counts for {amount}");
    }
}

#[test]
fn greedy_is_not_always_optimal() {
    // Greedy takes 4 + 1 + 1; the best answer is 3 + 3.
    assert_eq!(min_coins(6, &[1, 3, 4]), Some(3));
    assert_eq!(min_coins_exact(6, &[1, 3, 4]), Some(2));
}

#[test]
fn exact_finds_what_greedy_misses() {
    // Greedy takes 4 and is stuck with 2 left; 3 + 3 works.
    assert_eq!(min_coins(6, &[4, 3]), None);
    assert_eq!(min_coins_exact(6, &[4, 3]), Some(2));
}

#[test]
fn exact_reports_impossible_amounts() {
    assert_eq!(min_coins_exact(7, &[2, 4]), None);
    assert_eq!(min_coins_exact(1, &[]), None);
}

#[test]
fn exact_agrees_with_greedy_on_us_coins() {
    for amount in 0..=500 {
        assert_eq!(
            min_coins_exact(amount, &US_COINS),
            min_coins(amount, &US_COINS),
            "amount {amount}"
        );
    }
}

#[test]
fn exact_handles_larger_amounts() {
    assert_eq!(min_coins_exact(10_000, &[1, 7, 23, 97]), Some(106));
}
