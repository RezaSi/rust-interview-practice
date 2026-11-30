# Learning Materials for Word Frequency Counter

## `HashMap`

`std::collections::HashMap<K, V>` stores key-value pairs with O(1) average lookup and insertion. Keys need `Eq + Hash`, which `String`, integers and most standard types already implement.

```rust
use std::collections::HashMap;

let mut ages: HashMap<String, u32> = HashMap::new();
ages.insert("alice".to_string(), 30);

if let Some(age) = ages.get("alice") {   // look up with a &str, no String needed
    println!("{age}");
}
```

`get` takes a reference to anything the key type can be borrowed as, so a `HashMap<String, _>` can be queried with a `&str`.

Iteration order is random and changes from run to run. If you need the keys sorted, collect them and sort, or use `BTreeMap`, which keeps its keys in order.

## The Entry API

Counting is the textbook use of `entry`:

```rust
let mut counts: HashMap<String, usize> = HashMap::new();
for word in ["a", "b", "a"] {
    *counts.entry(word.to_string()).or_insert(0) += 1;
}
// {"a": 2, "b": 1}
```

`entry(key)` returns either an occupied or a vacant slot, and `or_insert(0)` fills a vacant one and gives back `&mut usize`. Compared with "look it up, insert if missing, look it up again", it hashes the key once and makes the "check then insert" race-free by construction. `or_default()` does the same with the type's default value, and `and_modify` lets you change an existing value differently from how you insert a new one.

## Working with Characters

The `char` type has methods to classify characters:

```rust
'a'.is_alphabetic();         // true
'ü'.is_alphanumeric();       // true, Unicode-aware
'ü'.is_ascii_alphanumeric(); // false
'7'.is_numeric();            // true
'-'.is_alphanumeric();       // false
```

Lowercasing is more complicated than it looks. `char::to_lowercase` returns an iterator, because some characters lowercase to several: `'İ'` (Turkish dotted capital I) becomes `i` followed by a combining dot. That's why you see `flat_map(char::to_lowercase)` when building a lowercase string one character at a time. For a whole string, `str::to_lowercase` does it for you.

## Splitting with a Predicate

`split` accepts a character, a string, or a closure:

```rust
let parts: Vec<&str> = "a1-b2_c3".split(|c: char| !c.is_alphanumeric()).collect();
assert_eq!(parts, ["a1", "b2", "c3"]);

let parts: Vec<&str> = "a--b".split('-').collect();
assert_eq!(parts, ["a", "", "b"]); // consecutive separators produce empty pieces
```

The pieces borrow from the original text, so splitting doesn't allocate. You only pay for new `String`s when you build the lowercase words.

## Sorting by Several Keys

`sort_by` takes a closure that returns an `std::cmp::Ordering`. `Ordering::then_with` runs a second comparison only when the first one says "equal", which makes tie-breaking easy to read:

```rust
let mut people = vec![("bob", 25), ("alice", 30), ("carol", 25)];
people.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(b.0)));
// [("bob", 25), ("carol", 25), ("alice", 30)]
```

Swapping the operands (`b.1.cmp(&a.1)`) reverses the order. `sort_unstable_by` is a little faster when equal elements don't need to keep their original order, which is the case once ties are broken explicitly.

For a top-k query over a very large number of words, a `BinaryHeap` of size k avoids sorting everything. For a few thousand words, sorting is simpler and fast enough.

## Coming from Go

If you solved this challenge in the Go track:

- **Counting:** Go's `counts[word]++` works because reading a missing key gives the zero value. Rust's `HashMap` has no implicit zero values, so you write `*counts.entry(word).or_insert(0) += 1`.
- **Splitting:** `strings.FieldsFunc(text, func(r rune) bool { ... })` is `text.split(|c: char| ...)`, except that Rust keeps the empty pieces, so add a `filter`.
- **Characters:** `unicode.IsLetter` and `unicode.IsDigit` are `char::is_alphabetic` and `char::is_numeric`. Ranging over a Go string gives runes; `str::chars` gives `char`s.
- **Sorting:** `sort.Slice(s, func(i, j int) bool { ... })` returns "less than"; Rust's `sort_by` returns a full `Ordering`, which makes multi-key comparisons with `then_with` straightforward.
- **Map order:** Go and Rust both randomize map iteration. Neither will give you a stable order by accident.

## Further Reading

- [The Rust Book: Storing Keys with Associated Values in Hash Maps](https://doc.rust-lang.org/book/ch08-03-hash-maps.html)
- [`HashMap::entry`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.entry)
- [`char` methods in the standard library](https://doc.rust-lang.org/std/primitive.char.html)
- [`Ordering::then_with`](https://doc.rust-lang.org/std/cmp/enum.Ordering.html#method.then_with)
