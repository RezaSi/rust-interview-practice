use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use challenge_23::{kmp_search, naive_pattern_match, prefix_table, rabin_karp_search};

type Search = fn(&str, &str) -> Vec<usize>;

/// A text, a pattern, and every position where the pattern starts.
type Case = (&'static str, &'static str, &'static [usize]);

const CASES: &[Case] = &[
    ("ABABDABACDABABCABAB", "ABABCABAB", &[10]),
    ("AABAACAADAABAABA", "AABA", &[0, 9, 12]),
    ("GEEKSFORGEEKS", "GEEK", &[0, 8]),
    ("AAAAAA", "AA", &[0, 1, 2, 3, 4]),
    ("ACACACACGTACACACA", "ACACACA", &[0, 10]),
    ("ABCDEFG", "XYZ", &[]),
    ("ABCDEF", "ABCDEF", &[0]),
    ("ABC", "ABCDEF", &[]),
    ("ABCDEFG", "", &[]),
    ("", "ABC", &[]),
    ("", "", &[]),
    (
        "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Nulla facilisi.",
        "sit",
        &[18],
    ),
];

/// `é`, `日` and `🦀` take two, three and four bytes, so byte offsets and
/// character counts differ here.
const UNICODE_CASES: &[Case] = &[
    ("café café", "fé", &[2, 8]),
    ("café café", "é", &[3, 9]),
    ("日本語の日本", "日本", &[0, 12]),
    ("🦀 Rust 🦀", "🦀", &[0, 10]),
];

fn check(name: &str, search: Search, cases: &[Case]) {
    for &(text, pattern, expected) in cases {
        assert_eq!(
            search(text, pattern),
            expected,
            "{name}({text:?}, {pattern:?})"
        );
    }
}

fn check_byte_offsets(name: &str, search: Search) {
    for &(text, pattern, expected) in UNICODE_CASES {
        assert_eq!(
            search(text, pattern),
            expected,
            "{name}({text:?}, {pattern:?}): positions are byte offsets, not character counts"
        );
    }
}

/// Every byte offset where the rest of `text` starts with `pattern`. Slow,
/// but obviously right.
fn positions_by_slicing(text: &str, pattern: &str) -> Vec<usize> {
    if pattern.is_empty() {
        return Vec::new();
    }
    (0..text.len())
        .filter(|&offset| text.as_bytes()[offset..].starts_with(pattern.as_bytes()))
        .collect()
}

/// A small deterministic pseudo-random generator (xorshift), so the inputs are
/// the same on every run.
struct XorShift(u64);

impl XorShift {
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % bound as u64) as usize
    }

    fn pick(&mut self, alphabet: &[char]) -> char {
        alphabet[self.below(alphabet.len())]
    }
}

/// A pattern of up to eight characters, and a text pieced together from
/// prefixes of the pattern and single characters. That gives plenty of
/// overlapping matches and near misses, which is where KMP's fallbacks and
/// Rabin-Karp's window updates go wrong.
fn generated_case(random: &mut XorShift) -> (String, String) {
    let alphabet: &[char] = if random.below(2) == 0 {
        &['a', 'b']
    } else {
        &['a', 'b', 'é']
    };
    let pattern: Vec<char> = (0..random.below(9))
        .map(|_| random.pick(alphabet))
        .collect();
    let length = random.below(50);
    let mut text = Vec::new();
    while text.len() < length {
        if random.below(2) == 0 {
            let prefix = random.below(pattern.len() + 1);
            text.extend_from_slice(&pattern[..prefix]);
        } else {
            text.push(random.pick(alphabet));
        }
    }
    (text.into_iter().collect(), pattern.into_iter().collect())
}

fn check_generated(name: &str, search: Search) {
    let mut random = XorShift(0x2545_f491_4f6c_dd1d);
    for _ in 0..3_000 {
        let (text, pattern) = generated_case(&mut random);
        assert_eq!(
            search(&text, &pattern),
            positions_by_slicing(&text, &pattern),
            "{name}({text:?}, {pattern:?})"
        );
    }
}

/// Runs `search` on 10 MB of `a` with a pattern of a million `a`s and one `b`
/// in the middle. Checking every position compares half a million bytes at
/// each of nine million positions; a linear-time search reads each byte only
/// a few times and finishes in well under a second, even in a debug build.
fn check_linear_time(name: &str, search: Search) {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let half = "a".repeat(500_000);
        let pattern = format!("{half}b{half}");
        let text = "a".repeat(10_000_000);
        let _ = tx.send(search(&text, &pattern).len());
    });
    match rx.recv_timeout(Duration::from_secs(5)) {
        Ok(0) => {}
        Ok(count) => panic!("{name} found {count} matches in a text that has none"),
        Err(RecvTimeoutError::Timeout) => {
            panic!("{name} took longer than 5s on 10 MB of text, so it isn't linear")
        }
        Err(RecvTimeoutError::Disconnected) => panic!("{name} panicked"),
    }
}

#[test]
fn naive_finds_every_occurrence() {
    check("naive_pattern_match", naive_pattern_match, CASES);
}

#[test]
fn naive_reports_byte_offsets() {
    check_byte_offsets("naive_pattern_match", naive_pattern_match);
}

#[test]
fn naive_finds_matches_in_generated_text() {
    check_generated("naive_pattern_match", naive_pattern_match);
}

#[test]
fn prefix_table_examples() {
    assert_eq!(prefix_table(b""), Vec::<usize>::new());
    assert_eq!(prefix_table(b"A"), [0]);
    assert_eq!(prefix_table(b"AAAA"), [0, 1, 2, 3]);
    assert_eq!(prefix_table(b"ABCD"), [0, 0, 0, 0]);
    assert_eq!(prefix_table(b"ABABCABAB"), [0, 0, 1, 2, 0, 1, 2, 3, 4]);
    assert_eq!(
        prefix_table(b"AABAACAABAA"),
        [0, 1, 0, 1, 2, 0, 1, 2, 3, 4, 5]
    );
    assert_eq!(prefix_table(b"ACACACA"), [0, 0, 1, 2, 3, 4, 5]);
}

#[test]
fn prefix_table_falls_back_to_shorter_borders() {
    // At the last byte of "AAACAAAA", the border "AAA" can't grow (the next
    // pattern byte is 'C'), but the shorter border "AA" can, which gives 3.
    // Starting over from zero would give 1.
    assert_eq!(prefix_table(b"AAACAAAA"), [0, 1, 2, 0, 1, 2, 3, 3]);
    assert_eq!(prefix_table(b"ABACABAB"), [0, 0, 1, 0, 1, 2, 3, 2]);
}

#[test]
fn kmp_finds_every_occurrence() {
    check("kmp_search", kmp_search, CASES);
}

#[test]
fn kmp_reports_byte_offsets() {
    check_byte_offsets("kmp_search", kmp_search);
}

#[test]
fn kmp_finds_matches_in_generated_text() {
    check_generated("kmp_search", kmp_search);
}

#[test]
fn kmp_runs_in_linear_time() {
    check_linear_time("kmp_search", kmp_search);
}

#[test]
fn rabin_karp_finds_every_occurrence() {
    check("rabin_karp_search", rabin_karp_search, CASES);
}

#[test]
fn rabin_karp_reports_byte_offsets() {
    check_byte_offsets("rabin_karp_search", rabin_karp_search);
}

#[test]
fn rabin_karp_finds_matches_in_generated_text() {
    check_generated("rabin_karp_search", rabin_karp_search);
}

#[test]
fn rabin_karp_checks_the_bytes_when_hashes_match() {
    // Weak hashes collide on these: "cab" and "bca" have the same bytes as
    // "abc" in a different order, and with base 256 and wrapping u64
    // arithmetic only the last eight bytes of a window affect its hash.
    let cases: &[Case] = &[
        ("cab bca abc", "abc", &[8]),
        (
            "12345678-abcdefgh needle-abcdefgh",
            "needle-abcdefgh",
            &[18],
        ),
    ];
    check("rabin_karp_search", rabin_karp_search, cases);
}

#[test]
fn rabin_karp_runs_in_linear_time() {
    check_linear_time("rabin_karp_search", rabin_karp_search);
}
