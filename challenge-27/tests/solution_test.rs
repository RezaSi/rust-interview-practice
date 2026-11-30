use std::hash::Hash;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use challenge_27::{
    Pair, Queue, Set, Stack, contains, filter, find_index, map, reduce, remove_duplicates,
};

/// A type that can't be cloned, copied or defaulted, to check that the
/// containers don't need any of that.
#[derive(Debug, PartialEq)]
struct Ticket(u32);

fn sorted<T: Ord + Clone + Hash>(set: &Set<T>) -> Vec<T> {
    let mut items: Vec<T> = set.iter().cloned().collect();
    items.sort();
    items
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
fn pair_new_and_swap() {
    let pair = Pair::new("answer", 42);
    assert_eq!((pair.first, pair.second), ("answer", 42));
    assert_eq!(
        pair.swap(),
        Pair {
            first: 42,
            second: "answer"
        }
    );

    // swap takes the pair by value, so it works for values that can't be
    // copied.
    let owned = Pair::new(String::from("key"), vec![1, 2, 3]);
    assert_eq!(owned.swap(), Pair::new(vec![1, 2, 3], String::from("key")));
}

#[test]
fn pair_from_a_tuple() {
    assert_eq!(Pair::from(("x", 1.5)), Pair::new("x", 1.5));
    let pair: Pair<char, bool> = ('a', true).into();
    assert_eq!(
        pair,
        Pair {
            first: 'a',
            second: true
        }
    );
}

#[test]
fn stack_is_last_in_first_out() {
    let mut stack = Stack::new();
    for n in [1, 2, 3] {
        stack.push(n);
    }
    assert_eq!(stack.peek(), Some(&3));
    assert_eq!(stack.len(), 3, "peek doesn't remove anything");
    assert_eq!(stack.pop(), Some(3));
    assert_eq!(stack.pop(), Some(2));
    assert_eq!(stack.len(), 1);
    stack.push(4);
    assert_eq!(stack.pop(), Some(4));
    assert_eq!(stack.pop(), Some(1));
    assert!(stack.is_empty());
}

#[test]
fn empty_stack_returns_none() {
    let mut stack: Stack<String> = Stack::default();
    assert_eq!(stack.pop(), None);
    assert_eq!(stack.peek(), None);
    stack.push(String::from("only"));
    assert_eq!(stack.pop().as_deref(), Some("only"));
    assert_eq!(stack.pop(), None);
    assert!(stack.is_empty());
}

#[test]
fn stack_holds_values_that_cannot_be_copied() {
    let mut stack = Stack::new();
    stack.push(Ticket(1));
    stack.push(Ticket(2));
    assert_eq!(stack.peek(), Some(&Ticket(2)));
    assert_eq!(stack.pop(), Some(Ticket(2)));
    assert_eq!(stack.len(), 1);
}

#[test]
fn queue_is_first_in_first_out() {
    let mut queue = Queue::new();
    for word in ["first", "second", "third"] {
        queue.enqueue(word);
    }
    assert_eq!(queue.front(), Some(&"first"));
    assert_eq!(queue.len(), 3, "front doesn't remove anything");
    assert_eq!(queue.dequeue(), Some("first"));
    assert_eq!(queue.dequeue(), Some("second"));
    queue.enqueue("fourth");
    assert_eq!(queue.dequeue(), Some("third"));
    assert_eq!(queue.dequeue(), Some("fourth"));
    assert!(queue.is_empty());
}

#[test]
fn empty_queue_returns_none() {
    let mut queue: Queue<Ticket> = Queue::default();
    assert_eq!(queue.dequeue(), None);
    assert_eq!(queue.front(), None);
    queue.enqueue(Ticket(7));
    assert_eq!(queue.front(), Some(&Ticket(7)));
    assert_eq!(queue.dequeue(), Some(Ticket(7)));
    assert_eq!(queue.dequeue(), None);
}

#[test]
fn set_insert_contains_remove() {
    let mut set = Set::new();
    assert!(set.insert(1), "1 is new");
    assert!(!set.insert(1), "1 is already in the set");
    assert!(set.insert(2));
    assert_eq!(set.len(), 2);
    assert!(set.contains(&1));
    assert!(!set.contains(&3));
    assert!(set.remove(&1));
    assert!(!set.remove(&1), "1 was already removed");
    assert!(!set.remove(&42));
    assert_eq!(sorted(&set), [2]);
}

#[test]
fn set_of_strings_can_be_searched_with_str() {
    let mut fruits: Set<String> = Set::new();
    fruits.insert(String::from("apple"));
    fruits.insert(String::from("pear"));
    assert!(fruits.contains("apple"));
    assert!(!fruits.contains("plum"));
    assert!(fruits.remove("pear"));
    assert_eq!(sorted(&fruits), ["apple"]);
}

#[test]
fn set_from_an_iterator() {
    let set: Set<i32> = [3, 1, 2, 3, 1].into_iter().collect();
    assert_eq!(set.len(), 3);
    assert_eq!(sorted(&set), [1, 2, 3]);
    let words: Set<&str> = "the cat saw the dog".split(' ').collect();
    assert_eq!(sorted(&words), ["cat", "dog", "saw", "the"]);
}

#[test]
fn set_union_intersection_difference() {
    let a: Set<i32> = [1, 2, 3].into_iter().collect();
    let b: Set<i32> = [3, 4, 5].into_iter().collect();
    assert_eq!(sorted(&a.union(&b)), [1, 2, 3, 4, 5]);
    assert_eq!(sorted(&a.intersection(&b)), [3]);
    assert_eq!(sorted(&a.difference(&b)), [1, 2]);
    assert_eq!(sorted(&b.difference(&a)), [4, 5]);
    // The originals are unchanged.
    assert_eq!(sorted(&a), [1, 2, 3]);
    assert_eq!(sorted(&b), [3, 4, 5]);

    let empty = Set::new();
    assert_eq!(sorted(&a.union(&empty)), [1, 2, 3]);
    assert!(a.intersection(&empty).is_empty());
    assert!(empty.difference(&a).is_empty());
}

#[test]
fn filter_keeps_matching_items() {
    let numbers = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    assert_eq!(filter(&numbers, |n| n % 2 == 0), [2, 4, 6, 8, 10]);
    assert_eq!(filter(&numbers, |&n| n > 100), Vec::<i32>::new());
    let words = [
        String::from("apple"),
        String::from("kiwi"),
        String::from("banana"),
    ];
    assert_eq!(filter(&words, |word| word.len() > 4), ["apple", "banana"]);
    let empty: [i32; 0] = [];
    assert_eq!(filter(&empty, |_| true), Vec::<i32>::new());
}

#[test]
fn map_transforms_each_item() {
    assert_eq!(map(&[1, 2, 3, 4], |n| n * n), [1, 4, 9, 16]);
    assert_eq!(map(&[1, 2, 3], |n| n.to_string()), ["1", "2", "3"]);
    assert_eq!(map(&["a", "bb", "ccc"], |s| s.len()), [1, 2, 3]);
    let tickets = [Ticket(5), Ticket(6)];
    assert_eq!(map(&tickets, |ticket| ticket.0 * 10), [50, 60]);
    let empty: [i32; 0] = [];
    assert_eq!(map(&empty, |n| n + 1), Vec::<i32>::new());
}

#[test]
fn reduce_combines_items_into_one_value() {
    assert_eq!(reduce(&[1, 2, 3, 4, 5], 0, |sum, n| sum + n), 15);
    assert_eq!(reduce(&[1, 2, 3, 4, 5], 1, |product, n| product * n), 120);
    let empty: [i32; 0] = [];
    assert_eq!(reduce(&empty, 42, |total, n| total + n), 42);
    let words = ["Hello", ", ", "world"];
    let sentence = reduce(&words, String::new(), |mut sentence, word| {
        sentence.push_str(word);
        sentence
    });
    assert_eq!(sentence, "Hello, world");
}

#[test]
fn callbacks_can_change_what_they_capture() {
    let mut calls = 0;
    let evens = filter(&[1, 2, 3, 4], |n| {
        calls += 1;
        n % 2 == 0
    });
    assert_eq!(evens, [2, 4]);
    assert_eq!(calls, 4, "filter calls the predicate once per item");

    let mut total = 0;
    let running_totals = map(&[1, 2, 3, 4], |n| {
        total += n;
        total
    });
    assert_eq!(running_totals, [1, 3, 6, 10]);
}

#[test]
fn contains_and_find_index() {
    let numbers = [1, 2, 3, 4, 5, 3];
    assert!(contains(&numbers, &3));
    assert!(!contains(&numbers, &6));
    assert_eq!(
        find_index(&numbers, &3),
        Some(2),
        "the first 3 is at index 2"
    );
    assert_eq!(find_index(&numbers, &6), None);
    let empty: [i32; 0] = [];
    assert!(!contains(&empty, &1));
    assert_eq!(find_index(&empty, &1), None);
    let names = [String::from("ann"), String::from("bob")];
    assert_eq!(find_index(&names, &String::from("bob")), Some(1));
}

#[test]
fn remove_duplicates_keeps_first_occurrences_in_order() {
    assert_eq!(
        remove_duplicates(&[1, 2, 2, 3, 1, 4, 5, 4]),
        [1, 2, 3, 4, 5]
    );
    assert_eq!(
        remove_duplicates(&["b", "a", "b", "c", "a"]),
        ["b", "a", "c"]
    );
    assert_eq!(remove_duplicates(&[7, 7, 7]), [7]);
    let empty: [i32; 0] = [];
    assert_eq!(remove_duplicates(&empty), Vec::<i32>::new());
}

#[test]
fn remove_duplicates_runs_in_linear_time() {
    // 200,000 numbers, each of them twice. Checking every number against
    // everything kept so far takes about 20 billion comparisons; a HashSet
    // needs 400,000 lookups.
    let unique = finishes_within(5, "remove_duplicates on 400,000 numbers", || {
        let numbers: Vec<u64> = (0..200_000).chain(0..200_000).collect();
        remove_duplicates(&numbers)
    });
    assert_eq!(unique.len(), 200_000);
    assert!(unique.into_iter().eq(0..200_000));
}
