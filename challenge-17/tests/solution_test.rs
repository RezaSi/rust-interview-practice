use challenge_17::{is_number_palindrome, is_palindrome};

#[test]
fn empty_and_single_characters_are_palindromes() {
    assert!(is_palindrome(""));
    assert!(is_palindrome("a"));
    assert!(is_palindrome("7"));
}

#[test]
fn simple_words() {
    assert!(is_palindrome("racecar"));
    assert!(is_palindrome("abba"));
    assert!(!is_palindrome("hello"));
    assert!(!is_palindrome("ab"));
}

#[test]
fn case_is_ignored() {
    assert!(is_palindrome("RaceCar"));
    assert!(is_palindrome("Abba"));
}

#[test]
fn spaces_and_punctuation_are_ignored() {
    assert!(is_palindrome("never odd or even"));
    assert!(is_palindrome("A man, a plan, a canal: Panama"));
    assert!(is_palindrome("Madam, I'm Adam"));
    assert!(!is_palindrome("A man, a plan, a canal: Suez"));
}

#[test]
fn digits_count_as_characters() {
    assert!(is_palindrome("12321"));
    assert!(!is_palindrome("12345"));
    assert!(is_palindrome("A1b2c3c2b1A"));
    assert!(!is_palindrome("A1b2c3d4e5"));
}

#[test]
fn nothing_left_after_filtering_is_a_palindrome() {
    assert!(is_palindrome("!@#$%^&*()"));
    assert!(is_palindrome("          "));
}

#[test]
fn letters_outside_ascii() {
    assert!(is_palindrome("А роза упала на лапу Азора"));
    assert!(is_palindrome("Été"));
    assert!(!is_palindrome("Été é"));
    assert!(is_palindrome("😊1221😊"), "emoji aren't letters or digits");
}

#[test]
fn long_input() {
    let long = format!("a{}a", "b".repeat(10_000));
    assert!(is_palindrome(&long));

    let almost = format!("a{}c", "b".repeat(10_000));
    assert!(!is_palindrome(&almost));
}

#[test]
fn single_digit_numbers_are_palindromes() {
    for n in 0..10 {
        assert!(is_number_palindrome(n), "{n}");
    }
}

#[test]
fn numbers() {
    assert!(is_number_palindrome(121));
    assert!(is_number_palindrome(1_221));
    assert!(is_number_palindrome(1_000_000_001));
    assert!(is_number_palindrome(12_345_678_987_654_321));
    assert!(!is_number_palindrome(10));
    assert!(!is_number_palindrome(123));
    assert!(!is_number_palindrome(1_000_000_000));
}

#[test]
fn the_largest_number_does_not_overflow() {
    // Reversed, 18446744073709551615 is bigger than u64::MAX.
    assert!(!is_number_palindrome(u64::MAX));
    assert!(!is_number_palindrome(u64::MAX - 5));
}
