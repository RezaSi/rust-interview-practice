# Hints for Cache with Multiple Eviction Policies

## Hint 1: Start From What Each Operation Has to Find
An LRU cache needs two things fast: the entry for a key (a `HashMap`), and the least recently used entry (one end of some ordering). It also has to move any entry to the other end of that ordering whenever it's used. That last part is why the classic design is a hash map pointing into a doubly linked list.

## Hint 2: A Linked List Made of Indexes
A list whose nodes point at each other in both directions doesn't fit Rust's ownership rules: each node would have two owners. Store the nodes in a `Vec` instead, and link them by index:

```rust
struct Node<K, V> {
    key: K,
    value: V,
    prev: Option<usize>,
    next: Option<usize>,
}
```

The `HashMap` maps each key to its node's index. Unlinking a node and linking it in somewhere else is a handful of index assignments. Keep a list of free slots so the space of removed nodes gets reused.

## Hint 3: LRU and FIFO Are Almost the Same
Both keep entries in a list and evict from the old end. The only difference is that LRU moves an entry to the new end when it's used, and FIFO doesn't. One list type can serve both.

## Hint 4: A Simpler First Version, in O(log n)
Give every use a number from a counter that only goes up. Keep a `BTreeMap<u64, K>` from that number to the key, and store each key's current number next to its value. The smallest number belongs to the least recently used entry, and `pop_first` removes it. Using an entry means removing its old number and inserting a new one.

## Hint 5: LFU in O(log n)
The same idea works for LFU with a pair as the key: a `BTreeMap<(u64, u64), K>` ordered by `(uses, last_used)`. Its first entry is the one to evict, and ties are broken by recency automatically, because tuples compare field by field.

## Hint 6: LFU in O(1)
Keep one linked list for each use count, plus the smallest count that currently has any entries. When an entry is used, move it from list `n` to the front of list `n + 1`; if list `n` was the smallest and is now empty, the smallest becomes `n + 1`. A newly added entry always makes the smallest count 1. Evict from the back of the smallest list.

## Hint 7: Returning a Reference From `get`
`get` updates the bookkeeping and returns `Option<&V>`. The borrow checker is happiest if you do every update first (counts, list order) and look the value up only as the last step, returning the reference straight away.

## Hint 8: Careful With Lazy Deletion
If `remove` only takes the key out of the map and leaves it in a queue to be skipped later, two things go wrong. A key that's removed and added again sits in the queue twice, and the old copy mustn't evict the new entry. And if nothing gets evicted, the stale copies pile up forever. Either clean them up, or use a structure that can remove from the middle, like the list in Hint 2.

## Hint 9: The Thread-Safe Wrapper
Put the cache in a `Mutex`. Every method locks it, calls the inner cache and returns. `get` has to clone the value, because a reference into the cache can't outlive the lock guard. A `RwLock` doesn't help here: `get` changes the cache, so it would need the write lock anyway.
