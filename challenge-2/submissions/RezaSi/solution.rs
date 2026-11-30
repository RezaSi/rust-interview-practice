/// Returns `s` with its characters in reverse order.
pub fn reverse_string(s: &str) -> String {
    s.chars().rev().collect()
}

/// Returns the words of `s` in reverse order, separated by single spaces.
pub fn reverse_words(s: &str) -> String {
    s.split_whitespace().rev().collect::<Vec<_>>().join(" ")
}
