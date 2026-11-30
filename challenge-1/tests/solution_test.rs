use challenge_1::{checked_sum, sum};

#[test]
fn sum_of_positive_numbers() {
    assert_eq!(sum(2, 3), 5);
}

#[test]
fn sum_of_zeros() {
    assert_eq!(sum(0, 0), 0);
}

#[test]
fn sum_of_negative_numbers() {
    assert_eq!(sum(-2, -3), -5);
}

#[test]
fn sum_with_mixed_signs() {
    assert_eq!(sum(-5, 10), 5);
    assert_eq!(sum(5, -10), -5);
}

#[test]
fn sum_of_large_numbers() {
    assert_eq!(sum(1_000_000_000, 1_000_000_000), 2_000_000_000);
    assert_eq!(sum(-1_000_000_000, -1_000_000_000), -2_000_000_000);
}

#[test]
fn checked_sum_when_it_fits() {
    assert_eq!(checked_sum(2, 3), Some(5));
    assert_eq!(checked_sum(-7, 7), Some(0));
}

#[test]
fn checked_sum_at_the_edges() {
    assert_eq!(checked_sum(i32::MAX, 0), Some(i32::MAX));
    assert_eq!(checked_sum(i32::MIN, 0), Some(i32::MIN));
    assert_eq!(checked_sum(i32::MAX, i32::MIN), Some(-1));
}

#[test]
fn checked_sum_overflow() {
    assert_eq!(checked_sum(i32::MAX, 1), None);
    assert_eq!(checked_sum(2_000_000_000, 2_000_000_000), None);
}

#[test]
fn checked_sum_underflow() {
    assert_eq!(checked_sum(i32::MIN, -1), None);
    assert_eq!(checked_sum(-2_000_000_000, -2_000_000_000), None);
}
