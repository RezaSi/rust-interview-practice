/// Returns the sum of `a` and `b`.
pub fn sum(a: i32, b: i32) -> i32 {
    a + b
}

/// Returns the sum of `a` and `b`, or `None` if it doesn't fit in an `i32`.
pub fn checked_sum(a: i32, b: i32) -> Option<i32> {
    a.checked_add(b)
}
