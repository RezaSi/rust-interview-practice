/// Every position where `pattern` occurs in `text`, found by trying each
/// position in turn. Positions are byte offsets, like the ones `str::find`
/// returns.
pub fn naive_pattern_match(text: &str, pattern: &str) -> Vec<usize> {
    todo!(
        "check every position of a {}-byte text for a {}-byte pattern",
        text.len(),
        pattern.len()
    )
}

/// For each byte of `pattern`, the length of the longest proper prefix of
/// `pattern[..=i]` that is also a suffix of it. `kmp_search` uses this table
/// to know how much of the pattern still matches after a mismatch.
pub fn prefix_table(pattern: &[u8]) -> Vec<usize> {
    todo!(
        "build the prefix table for a {}-byte pattern",
        pattern.len()
    )
}

/// Every position where `pattern` occurs in `text`, using the
/// Knuth-Morris-Pratt algorithm.
pub fn kmp_search(text: &str, pattern: &str) -> Vec<usize> {
    todo!(
        "search a {}-byte text for a {}-byte pattern with KMP",
        text.len(),
        pattern.len()
    )
}

/// Every position where `pattern` occurs in `text`, using the Rabin-Karp
/// algorithm and a rolling hash.
pub fn rabin_karp_search(text: &str, pattern: &str) -> Vec<usize> {
    todo!(
        "search a {}-byte text for a {}-byte pattern with Rabin-Karp",
        text.len(),
        pattern.len()
    )
}
