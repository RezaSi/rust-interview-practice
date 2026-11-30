[View the Scoreboard](SCOREBOARD.md)

# Challenge 28: Cache with Multiple Eviction Policies

## Problem Statement

A cache keeps a limited number of entries and has to decide which one to drop when it's full. Implement three classic eviction policies behind one trait, a wrapper that lets several threads share a cache, and a function that picks the policy at runtime:

1. **LRU (least recently used):** evict the entry that hasn't been used for the longest time.
2. **LFU (least frequently used):** evict the entry that has been used the fewest times, and of those, the least recently used one.
3. **FIFO (first in, first out):** evict the entry that was added first, however much it has been used since.

Every operation should take O(1) time. "Design an LRU cache" is one of the most common coding questions with a system-design flavor, and in Rust it comes with a twist: the textbook answer, a hash map pointing into a doubly linked list, runs straight into the ownership rules.

## The `Cache` Trait

The starter code defines the trait that all three caches implement:

```rust
pub trait Cache {
    type Key;
    type Value;

    fn get(&mut self, key: &Self::Key) -> Option<&Self::Value>;
    fn put(&mut self, key: Self::Key, value: Self::Value);
    fn remove(&mut self, key: &Self::Key) -> Option<Self::Value>;
    fn clear(&mut self);
    fn len(&self) -> usize;
    fn capacity(&self) -> usize;
    fn hit_rate(&self) -> f64;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
```

- `get` takes `&mut self` because looking an entry up counts as using it, which changes what LRU and LFU evict next. Every `get` counts as a hit or a miss.
- `put` replaces the value if the key is already cached. Otherwise, if the cache is full, it evicts one entry first.
- `remove` returns the value it removed. `clear` removes every entry but keeps the hit and miss counts.
- `hit_rate` is the number of hits divided by the number of `get` calls, and 0.0 before the first `get`.

## Types and Function Signatures

```rust
impl<K: Hash + Eq + Clone, V> LruCache<K, V> {
    pub fn new(capacity: usize) -> Self
}
impl<K: Hash + Eq + Clone, V> Cache for LruCache<K, V> { /* ... */ }
// LfuCache and FifoCache look the same.

impl<C: Cache> ThreadSafeCache<C> {
    pub fn new(cache: C) -> Self
    pub fn get(&self, key: &C::Key) -> Option<C::Value> where C::Value: Clone
    pub fn put(&self, key: C::Key, value: C::Value)
    pub fn remove(&self, key: &C::Key) -> Option<C::Value>
    pub fn clear(&self)
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn capacity(&self) -> usize
    pub fn hit_rate(&self) -> f64
}

pub enum Policy { Lru, Lfu, Fifo }

pub fn new_cache<K, V>(policy: Policy, capacity: usize) -> Box<dyn Cache<Key = K, Value = V>>
```

The cache structs and `ThreadSafeCache` start with a placeholder field, `_marker`. Replace it with the fields your design needs.

## How Each Policy Treats an Entry

| | `get` on a cached key | `put` on a key that's already cached |
|---|---|---|
| LRU | makes it the most recently used | updates the value and makes it the most recently used |
| LFU | counts one more use and makes it the most recently used | updates the value, counts one more use and makes it the most recently used |
| FIFO | changes nothing | updates the value; the entry keeps its place in line |

A key that was removed and then added again is a new entry: under LFU its use count starts again at one, and under FIFO it joins the back of the line.

A cache with a capacity of 0 never stores anything.

## Requirements

1. `get`, `put` and `remove` take O(1) time. O(log n), using an ordered map, passes the tests too, but expect to be asked for O(1) in an interview. The tests run 800,000 operations in a scattered order on caches with room for 100,000 entries and give each policy 5 seconds, which a cache that searches a list of keys won't make.
2. Memory stays proportional to the number of entries. The tests add, read and remove 200,000 keys in a cache with room for 10 and fail if its memory keeps growing, which is what happens when removed entries are skipped later instead of cleaned up.
3. `ThreadSafeCache` can be shared between threads: the tests put it in an `Arc` and use it from eight threads at once. Its methods take `&self`, and `get` returns a clone of the value.

## Sample Input and Output

### Sample Input 1

```
let mut cache = LruCache::new(2);
cache.put("a", 1);
cache.put("b", 2);
cache.get(&"a");
cache.put("c", 3);
cache.get(&"b")
cache.get(&"a")
```

### Sample Output 1

```
None
Some(1)
```

### Sample Input 2

```
let mut cache = LfuCache::new(2);
cache.put("a", 1);
cache.put("b", 2);
cache.get(&"a");
cache.get(&"a");
cache.put("c", 3);
cache.get(&"b")
cache.get(&"c")
```

### Sample Output 2

```
None
Some(3)
```

### Sample Input 3

```
let mut cache = FifoCache::new(2);
cache.put("a", 1);
cache.put("b", 2);
cache.get(&"a");
cache.put("c", 3);
cache.get(&"a")
cache.get(&"b")
cache.hit_rate()
```

### Sample Output 3

```
None
Some(2)
0.6666666666666666
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 28` from the repository root. It copies the starter code to `challenge-28/submissions/<your-username>/solution.rs`.
- **Implement** the three caches, the wrapper and `new_cache`.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-28/submissions/<your-username>
cargo test
```

Or from the `challenge-28/` directory:

```bash
./run_tests.sh <your-username>
```
