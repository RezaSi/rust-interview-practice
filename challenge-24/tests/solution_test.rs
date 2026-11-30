use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use challenge_24::{lis_elements, lis_length, lis_length_dp};

/// Numbers and the length of their longest strictly increasing subsequence.
const CASES: &[(&[i32], usize)] = &[
    (&[10, 9, 2, 5, 3, 7, 101, 18], 4),
    (&[0, 1, 0, 3, 2, 3], 4),
    (&[7, 7, 7, 7, 7, 7, 7], 1),
    (&[4, 10, 4, 3, 8, 9], 3),
    (&[], 0),
    (&[5], 1),
    (&[5, 4, 3, 2, 1], 1),
    (&[1, 2, 3, 4, 5], 5),
    (&[3, 10, 2, 1, 20], 3),
    (&[50, 3, 10, 7, 40, 80], 4),
    (&[3, 4, 5, 1], 3),
    (&[-3, 5, -1, 4, 0, 3, 1, 2], 5),
    (&[i32::MIN, -1, 0, i32::MAX], 4),
    (&[0, -1, -2, i32::MIN], 1),
];

/// Equal numbers don't make a subsequence increasing.
const DUPLICATES: &[(&[i32], usize)] = &[
    (&[7, 7, 7, 7], 1),
    (&[1, 3, 3, 3, 5], 3),
    (&[2, 2, 1, 1, 3, 3], 2),
];

/// Shows short inputs in full and long ones by their ends.
fn show(nums: &[i32]) -> String {
    if nums.len() <= 20 {
        format!("{nums:?}")
    } else {
        let (start, end) = (&nums[..5], &nums[nums.len() - 5..]);
        format!("{start:?}...{end:?} ({} numbers)", nums.len())
    }
}

fn assert_valid_lis(nums: &[i32], lis: &[i32], expected_len: usize) {
    let call = format!("lis_elements({})", show(nums));
    assert_eq!(
        lis.len(),
        expected_len,
        "{call} returned {} numbers, but the longest increasing subsequence has {expected_len}",
        lis.len()
    );
    assert!(
        lis.windows(2).all(|pair| pair[0] < pair[1]),
        "{call} returned {}, which isn't strictly increasing",
        show(lis)
    );
    let mut rest = nums.iter();
    assert!(
        lis.iter().all(|wanted| rest.any(|num| num == wanted)),
        "{call} returned {}, which isn't a subsequence: its numbers don't all appear in nums in that order",
        show(lis)
    );
}

/// The answer found by trying every subset of `nums`. Only for short inputs.
fn brute_force_length(nums: &[i32]) -> usize {
    (0u32..1 << nums.len())
        .filter(|mask| {
            let chosen: Vec<i32> = (0..nums.len())
                .filter(|i| mask & (1 << i) != 0)
                .map(|i| nums[i])
                .collect();
            chosen.windows(2).all(|pair| pair[0] < pair[1])
        })
        .map(|mask| mask.count_ones() as usize)
        .max()
        .unwrap_or(0)
}

/// A small deterministic pseudo-random generator (xorshift), so the inputs are
/// the same on every run.
fn random_numbers(count: usize, seed: u64, range: u64) -> Vec<i32> {
    let mut state = seed;
    (0..count)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % range) as i32
        })
        .collect()
}

/// A thousand inputs of up to ten numbers between -5 and 5, so there are
/// plenty of duplicates.
fn generated_cases() -> Vec<Vec<i32>> {
    let numbers = random_numbers(5_500, 0x2545_f491_4f6c_dd1d, 11);
    let mut rest = numbers.as_slice();
    (0..=10)
        .cycle()
        .take(1_000)
        .map(|len| {
            let (case, after) = rest.split_at(len);
            rest = after;
            case.iter().map(|n| n - 5).collect()
        })
        .collect()
}

/// Even positions count up and odd positions count down, so the even
/// positions form the longest increasing subsequence: `len / 2` numbers.
fn interleaved(len: usize) -> Vec<i32> {
    (0..len)
        .map(|i| if i % 2 == 0 { i } else { len - i })
        .map(|n| n as i32)
        .collect()
}

/// 400 blocks of 500 numbers, each block counting down and above the one
/// before it. An increasing subsequence takes one number per block: 400.
fn descending_blocks() -> Vec<i32> {
    (0..400)
        .flat_map(|block| (0..500).rev().map(move |k| block * 500 + k))
        .collect()
}

fn finishes_within<T: Send + 'static>(
    seconds: u64,
    what: &str,
    f: impl FnOnce() -> T + Send + 'static,
) -> T {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(f());
    });
    match rx.recv_timeout(Duration::from_secs(seconds)) {
        Ok(value) => value,
        Err(RecvTimeoutError::Timeout) => panic!("{what} took longer than {seconds}s"),
        Err(RecvTimeoutError::Disconnected) => panic!("{what} panicked"),
    }
}

#[test]
fn lis_length_dp_examples() {
    for &(nums, expected) in CASES {
        assert_eq!(lis_length_dp(nums), expected, "lis_length_dp({nums:?})");
    }
}

#[test]
fn lis_length_dp_matches_brute_force() {
    for nums in generated_cases() {
        assert_eq!(
            lis_length_dp(&nums),
            brute_force_length(&nums),
            "lis_length_dp({nums:?})"
        );
    }
}

#[test]
fn lis_length_dp_handles_thousands_of_numbers() {
    // O(n²) is a few million steps here; trying every subsequence never ends.
    let length = finishes_within(5, "lis_length_dp on 3,000 numbers", || {
        lis_length_dp(&interleaved(3_000))
    });
    assert_eq!(length, 1_500);
}

#[test]
fn lis_length_examples() {
    for &(nums, expected) in CASES {
        assert_eq!(lis_length(nums), expected, "lis_length({nums:?})");
    }
}

#[test]
fn lis_length_matches_brute_force() {
    for nums in generated_cases() {
        assert_eq!(
            lis_length(&nums),
            brute_force_length(&nums),
            "lis_length({nums:?})"
        );
    }
}

#[test]
fn lis_length_runs_in_n_log_n() {
    // 200,000 numbers: O(n log n) is a few million steps, O(n²) is tens of
    // billions.
    let lengths = finishes_within(5, "lis_length on 200,000 numbers", || {
        [
            lis_length(&interleaved(200_000)),
            lis_length(&descending_blocks()),
            lis_length(&random_numbers(200_000, 0x9e37_79b9_7f4a_7c15, 1_000_000)),
        ]
    });
    assert_eq!(lengths, [100_000, 400, 885]);
}

#[test]
fn duplicates_are_not_increasing() {
    for &(nums, expected) in DUPLICATES {
        assert_eq!(lis_length_dp(nums), expected, "lis_length_dp({nums:?})");
        assert_eq!(lis_length(nums), expected, "lis_length({nums:?})");
        assert_valid_lis(nums, &lis_elements(nums), expected);
    }
}

#[test]
fn lis_elements_examples() {
    for &(nums, expected) in CASES {
        assert_valid_lis(nums, &lis_elements(nums), expected);
    }
}

#[test]
fn lis_elements_matches_brute_force() {
    for nums in generated_cases() {
        assert_valid_lis(&nums, &lis_elements(&nums), brute_force_length(&nums));
    }
}

#[test]
fn lis_elements_runs_in_n_log_n() {
    let inputs = [
        (interleaved(200_000), 100_000),
        (descending_blocks(), 400),
        (
            random_numbers(200_000, 0x9e37_79b9_7f4a_7c15, 1_000_000),
            885,
        ),
    ];
    for (nums, expected) in inputs {
        let input = nums.clone();
        let lis = finishes_within(5, "lis_elements on 200,000 numbers", move || {
            lis_elements(&input)
        });
        assert_valid_lis(&nums, &lis, expected);
    }
}
