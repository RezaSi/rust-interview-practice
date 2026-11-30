use std::cell::Cell;
use std::cmp::Ordering;

use challenge_21::{binary_search, binary_search_recursive, find_insert_position};

type Search = fn(&[i32], &i32) -> Option<usize>;

const SEARCHES: [(&str, Search); 2] = [
    ("binary_search", binary_search::<i32>),
    ("binary_search_recursive", binary_search_recursive::<i32>),
];

#[test]
fn empty_slice() {
    for (name, search) in SEARCHES {
        assert_eq!(search(&[], &5), None, "{name}");
    }
    assert_eq!(find_insert_position(&[], &5), 0);
}

#[test]
fn single_element() {
    for (name, search) in SEARCHES {
        assert_eq!(search(&[5], &5), Some(0), "{name}");
        assert_eq!(search(&[5], &7), None, "{name}");
        assert_eq!(search(&[5], &3), None, "{name}");
    }
}

#[test]
fn finds_every_element() {
    let items = [1, 3, 5, 7, 9];
    for (name, search) in SEARCHES {
        for (index, item) in items.iter().enumerate() {
            assert_eq!(
                search(&items, item),
                Some(index),
                "{name} looking for {item}"
            );
        }
    }
}

#[test]
fn missing_targets() {
    let items = [1, 3, 5, 7, 9];
    for (name, search) in SEARCHES {
        for target in [0, 4, 8, 10, i32::MIN, i32::MAX] {
            assert_eq!(search(&items, &target), None, "{name} looking for {target}");
        }
    }
}

#[test]
fn duplicates_return_any_matching_index() {
    let items = [1, 2, 2, 2, 2, 3];
    for (name, search) in SEARCHES {
        let index = search(&items, &2).expect("2 is in the slice");
        assert_eq!(items[index], 2, "{name}");
    }
}

#[test]
fn works_with_any_ordered_type() {
    let words = ["apple", "banana", "cherry", "date"];
    assert_eq!(binary_search(&words, &"cherry"), Some(2));
    assert_eq!(binary_search_recursive(&words, &"banana"), Some(1));
    assert_eq!(find_insert_position(&words, &"blueberry"), 2);
}

#[test]
fn insert_position() {
    let items = [2, 4, 6, 8];
    assert_eq!(find_insert_position(&items, &1), 0);
    assert_eq!(find_insert_position(&items, &5), 2);
    assert_eq!(find_insert_position(&items, &10), 4);
    assert_eq!(find_insert_position(&[5], &3), 0);
    assert_eq!(find_insert_position(&[1], &5), 1);
    assert_eq!(
        find_insert_position(&[1, 3, 5, 7, 9, 11, 13, 15, 17, 19], &10),
        5
    );
}

#[test]
fn insert_position_of_an_existing_value_is_its_first_index() {
    assert_eq!(find_insert_position(&[2, 4, 6, 8], &2), 0);
    assert_eq!(find_insert_position(&[2, 4, 6, 8], &6), 2);
    assert_eq!(find_insert_position(&[2, 4, 6, 8], &8), 3);
    assert_eq!(find_insert_position(&[1, 2, 2, 2, 3], &2), 1);
}

#[test]
fn large_slice() {
    let items: Vec<i32> = (0..1_000_000).map(|i| i * 2).collect();
    for (name, search) in SEARCHES {
        assert_eq!(search(&items, &0), Some(0), "{name}");
        assert_eq!(search(&items, &1_234_566), Some(617_283), "{name}");
        assert_eq!(search(&items, &1_999_998), Some(999_999), "{name}");
        assert_eq!(search(&items, &1_234_567), None, "{name}");
    }
    assert_eq!(find_insert_position(&items, &1_234_567), 617_284);
}

thread_local! {
    static COMPARISONS: Cell<usize> = const { Cell::new(0) };
}

/// An integer that counts how often it's compared.
#[derive(Debug, Clone, Copy)]
struct Counted(i32);

impl PartialEq for Counted {
    fn eq(&self, other: &Self) -> bool {
        COMPARISONS.with(|c| c.set(c.get() + 1));
        self.0 == other.0
    }
}

impl Eq for Counted {}

impl PartialOrd for Counted {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Counted {
    fn cmp(&self, other: &Self) -> Ordering {
        COMPARISONS.with(|c| c.set(c.get() + 1));
        self.0.cmp(&other.0)
    }
}

fn comparisons<T>(f: impl FnOnce() -> T) -> (T, usize) {
    COMPARISONS.with(|c| c.set(0));
    let result = f();
    (result, COMPARISONS.with(Cell::get))
}

#[test]
fn searching_takes_logarithmic_time() {
    // log2(1_000_000) is about 20, so 64 comparisons leaves plenty of room.
    let items: Vec<Counted> = (0..1_000_000).map(Counted).collect();
    let target = Counted(999_998);

    let (found, iterative) = comparisons(|| binary_search(&items, &target));
    assert_eq!(found, Some(999_998));
    let (found, recursive) = comparisons(|| binary_search_recursive(&items, &target));
    assert_eq!(found, Some(999_998));
    let (position, insert) = comparisons(|| find_insert_position(&items, &target));
    assert_eq!(position, 999_998);

    for (name, count) in [
        ("binary_search", iterative),
        ("binary_search_recursive", recursive),
        ("find_insert_position", insert),
    ] {
        assert!(
            count <= 64,
            "{name} made {count} comparisons on a million items"
        );
    }
}
