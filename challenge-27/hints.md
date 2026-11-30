# Hints for Generic Data Structures

## Hint 1: Let the Standard Library Do the Work
`Vec` already behaves like a stack (`push`, `pop`, `last`), `VecDeque` like a queue (`push_back`, `pop_front`, `front`), and `HashSet` like a set. Most methods here are one line. The interesting part is the types around them.

## Hint 2: `swap` Owns the Pair
`swap` takes `self` by value, so it owns both fields and can move them into the new pair without cloning anything: `Pair { first: self.second, second: self.first }`.

## Hint 3: Patterns in Parameters
A function parameter can be a pattern, which takes a tuple apart right in the signature:

```rust
fn from((first, second): (T, U)) -> Self
```

## Hint 4: Underscores and `mut`
The starter code names unused parameters with a leading underscore, like `_value`, to avoid warnings. Rename them when you use them. Calling an `FnMut` closure needs a mutable binding, so write `mut predicate: impl FnMut(&T) -> bool` in your version of `filter`.

## Hint 5: Borrowed Lookups Come for Free
`HashSet::contains` and `HashSet::remove` have exactly the `T: Borrow<Q>` signature that `Set::contains` and `Set::remove` have, so `self.items.contains(value)` just works.

## Hint 6: New Sets From Old Ones
`HashSet::union`, `intersection` and `difference` return iterators over `&T`. `.cloned()` turns those into owned `T`s, and `.collect()` builds a `Set` from them as soon as `FromIterator` is implemented. That one is short too: `Self { items: iter.into_iter().collect() }`.

## Hint 7: Iterator Adapters
Each slice function has an iterator method behind it: `filter` then `cloned`, `map`, `fold`, `any` and `position`.

## Hint 8: Removing Duplicates in One Pass
Remember the values you've seen in a `HashSet<&T>`. `HashSet::insert` returns `false` when the value was already there, which is exactly the question a `filter` needs answered.
