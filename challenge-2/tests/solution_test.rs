use challenge_2::{reverse_string, reverse_words};

#[test]
fn reverses_a_simple_word() {
    assert_eq!(reverse_string("hello"), "olleh");
}

#[test]
fn reverses_a_sentence() {
    assert_eq!(reverse_string("Rust is fun!"), "!nuf si tsuR");
}

#[test]
fn empty_string_stays_empty() {
    assert_eq!(reverse_string(""), "");
}

#[test]
fn palindrome_reads_the_same() {
    assert_eq!(reverse_string("madam"), "madam");
}

#[test]
fn special_characters() {
    assert_eq!(reverse_string("12345!@#$%"), "%$#@!54321");
}

#[test]
fn mixed_case_is_preserved() {
    assert_eq!(reverse_string("RustLang"), "gnaLtsuR");
}

#[test]
fn accented_letters_stay_intact() {
    assert_eq!(reverse_string("héllo"), "olléh");
}

#[test]
fn mixed_scripts() {
    assert_eq!(reverse_string("Golang Голанг 语言"), "言语 гналоГ gnaloG");
}

#[test]
fn emoji_stay_intact() {
    assert_eq!(reverse_string("🦀 crab"), "barc 🦀");
}

#[test]
fn reversing_twice_gives_back_the_input() {
    let input = "Ferris the crab 🦀 says héllo to 世界, 42 times!".repeat(20);
    assert_eq!(reverse_string(&reverse_string(&input)), input);
}

#[test]
fn reverses_word_order() {
    assert_eq!(reverse_words("Rust is fun"), "fun is Rust");
}

#[test]
fn single_word_is_unchanged() {
    assert_eq!(reverse_words("ownership"), "ownership");
}

#[test]
fn extra_whitespace_is_dropped() {
    assert_eq!(reverse_words("  Rust   is\tfun \n"), "fun is Rust");
    assert_eq!(reverse_words("   "), "");
    assert_eq!(reverse_words(""), "");
}

#[test]
fn words_keep_their_characters() {
    assert_eq!(reverse_words("héllo wörld 🦀"), "🦀 wörld héllo");
}
