use std::collections::HashMap;

use challenge_6::{count_word_frequency, most_frequent};

fn counts(pairs: &[(&str, usize)]) -> HashMap<String, usize> {
    pairs
        .iter()
        .map(|&(word, count)| (word.to_string(), count))
        .collect()
}

fn ranking(pairs: &[(&str, usize)]) -> Vec<(String, usize)> {
    pairs
        .iter()
        .map(|&(word, count)| (word.to_string(), count))
        .collect()
}

#[test]
fn counts_words_ignoring_case() {
    let result = count_word_frequency("The quick brown fox jumps over the lazy dog.");
    let expected = counts(&[
        ("the", 2),
        ("quick", 1),
        ("brown", 1),
        ("fox", 1),
        ("jumps", 1),
        ("over", 1),
        ("lazy", 1),
        ("dog", 1),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn punctuation_is_ignored() {
    let result =
        count_word_frequency("Hello, hello! How are you doing today? Today is a great day.");
    let expected = counts(&[
        ("hello", 2),
        ("how", 1),
        ("are", 1),
        ("you", 1),
        ("doing", 1),
        ("today", 2),
        ("is", 1),
        ("a", 1),
        ("great", 1),
        ("day", 1),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn apostrophes_are_dropped_inside_words() {
    let result = count_word_frequency("Rust, rust, RUST! Let's learn Rust. Don’t stop.");
    let expected = counts(&[
        ("rust", 4),
        ("lets", 1),
        ("learn", 1),
        ("dont", 1),
        ("stop", 1),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn whitespace_and_hyphens_separate_words() {
    let result = count_word_frequency("  Spaces,   tabs,\t\tand\nnew-lines are ignored!  ");
    let expected = counts(&[
        ("spaces", 1),
        ("tabs", 1),
        ("and", 1),
        ("new", 1),
        ("lines", 1),
        ("are", 1),
        ("ignored", 1),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn digits_are_part_of_words() {
    let result = count_word_frequency("Numbers123 and456 mixed789 content 2024");
    let expected = counts(&[
        ("numbers123", 1),
        ("and456", 1),
        ("mixed789", 1),
        ("content", 1),
        ("2024", 1),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn text_without_words_gives_an_empty_map() {
    assert!(count_word_frequency("").is_empty());
    assert!(count_word_frequency("  ... !!! -- ''  ").is_empty());
}

#[test]
fn letters_outside_ascii_are_words_too() {
    let result = count_word_frequency("Grüße, grüße! Ça va? ÇA VA.");
    let expected = counts(&[("grüße", 2), ("ça", 2), ("va", 2)]);
    assert_eq!(result, expected);
}

#[test]
fn counts_are_exact_for_long_text() {
    let text = "ownership borrowing ".repeat(1_000) + "lifetimes";
    let result = count_word_frequency(&text);
    let expected = counts(&[("ownership", 1_000), ("borrowing", 1_000), ("lifetimes", 1)]);
    assert_eq!(result, expected);
}

#[test]
fn most_frequent_orders_by_count() {
    let result = most_frequent("a b b c c c d d d d", 3);
    assert_eq!(result, ranking(&[("d", 4), ("c", 3), ("b", 2)]));
}

#[test]
fn ties_are_broken_alphabetically() {
    let result = most_frequent("pear apple fig apple pear fig kiwi", 3);
    assert_eq!(result, ranking(&[("apple", 2), ("fig", 2), ("pear", 2)]));
}

#[test]
fn most_frequent_with_n_larger_than_the_word_count() {
    let result = most_frequent("One fish, two fish.", 10);
    assert_eq!(result, ranking(&[("fish", 2), ("one", 1), ("two", 1)]));
}

#[test]
fn most_frequent_edge_cases() {
    assert!(most_frequent("some words here", 0).is_empty());
    assert!(most_frequent("", 5).is_empty());
}
