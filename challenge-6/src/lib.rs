use std::collections::HashMap;

/// Counts how often each word appears in `text`, ignoring case and punctuation.
pub fn count_word_frequency(text: &str) -> HashMap<String, usize> {
    todo!("count the words in {text:?}")
}

/// Returns the `n` most frequent words with their counts, most frequent first.
/// Words with the same count are ordered alphabetically.
pub fn most_frequent(text: &str, n: usize) -> Vec<(String, usize)> {
    todo!("find the {n} most frequent words in {text:?}")
}
