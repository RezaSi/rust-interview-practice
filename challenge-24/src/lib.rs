/// The length of the longest strictly increasing subsequence of `nums`, using
/// the O(n²) dynamic programming solution.
pub fn lis_length_dp(nums: &[i32]) -> usize {
    todo!(
        "find the longest increasing subsequence of {} numbers in O(n²)",
        nums.len()
    )
}

/// The same length in O(n log n): keep the smallest value that can end an
/// increasing subsequence of each length, and binary search it.
pub fn lis_length(nums: &[i32]) -> usize {
    todo!(
        "find the longest increasing subsequence of {} numbers in O(n log n)",
        nums.len()
    )
}

/// One longest strictly increasing subsequence of `nums`, found in O(n log n).
pub fn lis_elements(nums: &[i32]) -> Vec<i32> {
    todo!(
        "pick out a longest increasing subsequence of {} numbers",
        nums.len()
    )
}
