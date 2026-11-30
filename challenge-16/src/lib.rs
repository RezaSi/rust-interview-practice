//! Each `slow_` function is correct but wasteful. Write the matching `fast_`
//! function: same results, much less work. Don't change the slow ones; the
//! tests use them as the reference.

/// Sorts with bubble sort: O(n²) comparisons.
pub fn slow_sort(data: &[i32]) -> Vec<i32> {
    let mut result = data.to_vec();
    for _ in 0..result.len() {
        for j in 1..result.len() {
            if result[j - 1] > result[j] {
                result.swap(j - 1, j);
            }
        }
    }
    result
}

/// Returns `data` sorted in ascending order.
pub fn fast_sort(data: &[i32]) -> Vec<i32> {
    todo!("sort {} numbers", data.len())
}

/// Concatenates `parts`, `repeat` times, building a brand-new string for every piece.
pub fn slow_concat(parts: &[&str], repeat: usize) -> String {
    let mut result = String::new();
    for _ in 0..repeat {
        for part in parts {
            result = format!("{result}{part}");
        }
    }
    result
}

/// Returns `parts` joined together, repeated `repeat` times.
pub fn fast_concat(parts: &[&str], repeat: usize) -> String {
    todo!("concatenate {parts:?} {repeat} times")
}

/// Sums the Fibonacci numbers F(1) through F(n), recomputing each from scratch.
pub fn slow_fib_sum(n: u32) -> u64 {
    fn fib(n: u32) -> u64 {
        if n <= 1 {
            u64::from(n)
        } else {
            fib(n - 1) + fib(n - 2)
        }
    }
    (1..=n).map(fib).sum()
}

/// Returns F(1) + F(2) + ... + F(n), where F(1) = F(2) = 1.
pub fn fast_fib_sum(n: u32) -> u64 {
    todo!("sum the first {n} Fibonacci numbers")
}

/// Finds every position where `pattern` occurs in `text`, ignoring ASCII case,
/// allocating a lowercase copy of everything and a new `String` per position.
pub fn slow_find_all(text: &str, pattern: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    if pattern.is_empty() {
        return found;
    }
    let lower_text = text.to_ascii_lowercase();
    let lower_pattern = pattern.to_ascii_lowercase();
    for start in 0..lower_text.len() {
        let end = start + lower_pattern.len();
        if let Some(candidate) = lower_text.get(start..end).map(str::to_string) {
            if candidate == lower_pattern {
                found.push((start, text[start..end].to_string()));
            }
        }
    }
    found
}

/// Every position where `pattern` occurs in `text` (ASCII case-insensitive,
/// overlapping matches included), with the matching part of `text`.
pub fn fast_find_all<'a>(text: &'a str, pattern: &str) -> Vec<(usize, &'a str)> {
    todo!("find {pattern:?} in {} bytes of text", text.len())
}

/// The distinct words of `text`, in order of first appearance, checking each
/// new word against every word seen so far.
pub fn slow_unique_words(text: &str) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        if !seen.contains(&word.to_string()) {
            seen.push(word.to_string());
        }
    }
    seen
}

/// The distinct words of `text`, in order of first appearance.
pub fn fast_unique_words(text: &str) -> Vec<&str> {
    todo!("deduplicate the words in {} bytes of text", text.len())
}
