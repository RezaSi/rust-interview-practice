# Learning Materials for Cache with Multiple Eviction Policies

## Why Eviction Policies Matter

A cache trades memory for speed: it keeps recent results close at hand so they don't have to be computed or fetched again. Memory is limited, so a full cache has to drop something, and the eviction policy decides what. A good policy keeps the entries that will be asked for again, which shows up as a higher hit rate, the share of lookups the cache can answer.

- **LRU** bets that what was used recently will be used again soon. It's the default choice for most workloads.
- **LFU** bets that popular entries stay popular. It handles a steady set of hot keys well, but it's slow to forget entries that were popular once.
- **FIFO** ignores usage altogether. It's the simplest, and it can't be confused by a burst of accesses to an entry that's about to go cold.

## LRU in O(1)

An LRU cache needs to find an entry by key, find the least recently used entry, and move any entry to the "most recent" end, all in O(1). A hash map does the first, and a doubly linked list ordered by recency does the other two, as long as the map points straight at the list nodes:

```
HashMap: "a" -> node 2, "b" -> node 0, "c" -> node 1

list:  oldest  [0: b] <-> [1: c] <-> [2: a]  newest
```

`get("b")` finds node 0 through the map, unlinks it and relinks it at the newest end. Evicting takes the oldest node and removes its key from the map. That's why the key is stored in the node too, and why the caches here need `K: Clone`: the key lives in both the map and the list.

## Linked Lists in Rust

In most languages, a doubly linked list is nodes holding pointers to their neighbors. In Rust, a node in the middle of such a list is pointed to by two others, and ownership doesn't allow two owners. There are four ways around it:

1. **A `Vec` of nodes linked by index.** Indexes are plain numbers, so nothing is borrowed, and any node can be reached in O(1). Removed nodes leave free slots to reuse. It's safe, fast and cache-friendly, and it's the recommended approach.
2. **`Rc<RefCell<Node>>` with `Weak` back links.** Safe, but verbose and slower, and `Rc` can't be sent to another thread, so such a cache can't go into the thread-safe wrapper.
3. **Raw pointers and `unsafe`.** This is what the popular `lru` crate does. It's fast, and it's on you to prove that no pointer dangles.
4. **`std::collections::LinkedList`.** It can only remove from the middle through cursors, which aren't stable yet.

The index-based version needs only a few operations:

```rust
fn detach(&mut self, index: usize) {
    let (prev, next) = (self.nodes[index].prev, self.nodes[index].next);
    match prev {
        Some(prev) => self.nodes[prev].next = next,
        None => self.oldest = next,
    }
    match next {
        Some(next) => self.nodes[next].prev = prev,
        None => self.newest = prev,
    }
}
```

and `attach_newest` is the mirror image. A reused slot raises one question: what if something still holds the old index? Here only the map holds indexes, and it's updated whenever a node is removed, so that can't happen. General-purpose arenas such as `slotmap` add a generation counter to each index to catch it.

## LFU in O(1) and O(log n)

The O(1) design, described by Shah, Mitra and Matani in 2010, keeps one recency-ordered list per use count, plus the smallest count that has any entries. A use moves an entry from list `n` to list `n + 1`; eviction takes the least recent entry of the smallest list.

An ordered map gives a much shorter O(log n) version: key a `BTreeMap` by `(uses, last_used)`, and its first entry is the one to evict. Tuples compare field by field, so the tie-break by recency comes for free.

## FIFO and the Trouble With Lazy Deletion

FIFO looks like it only needs a `VecDeque` of keys next to a `HashMap`. Removing a key from the middle of the queue is O(n), though, and the tempting shortcut, removing it from the map only and skipping it when it reaches the front, has two traps:

- A key that's removed and added again appears in the queue twice. If eviction only checks "is this key in the map?", the stale copy evicts the new entry.
- If entries keep getting removed and nothing gets evicted, the stale copies pile up and memory grows without bound.

Sequence numbers fix the first trap; periodic cleanup, or the linked list from the LRU section, fixes the second.

## Associated Types and Trait Objects

```rust
pub trait Cache {
    type Key;
    type Value;
    // ...
}
```

A cache has exactly one key type and one value type, so they're associated types rather than generic parameters (`Cache<K, V>`): an implementation picks them once, and code that uses a cache doesn't have to name them unless it wants to. A trait object names them like this: `Box<dyn Cache<Key = String, Value = i32>>`.

Being usable as `dyn Cache` puts a limit on the trait. `HashMap::get` accepts any borrowed form of the key (`get<Q>(&self, key: &Q) where K: Borrow<Q>`), but a method with its own type parameters can't be called through a trait object, because the vtable would need one entry per possible `Q`. So `Cache::get` takes `&Self::Key`.

## Sharing a Cache Between Threads

`ThreadSafeCache` wraps the cache in a `Mutex`, and its methods take `&self`, so an `Arc<ThreadSafeCache<C>>` can be cloned into as many threads as you like:

```rust
pub fn get(&self, key: &C::Key) -> Option<C::Value>
where
    C::Value: Clone,
{
    self.inner.lock().unwrap().get(key).cloned()
}
```

- **It returns a clone.** The reference from the inner `get` borrows the `MutexGuard`, which unlocks the cache when it's dropped at the end of the statement, so the reference can't leave the function. Store `Arc<T>` values if cloning them would be expensive.
- **`RwLock` doesn't help.** Reads are writes in an LRU or LFU cache, so `get` needs exclusive access anyway.
- **Poisoning.** If a thread panics while holding the lock, `lock()` returns an error from then on. `unwrap()` passes the panic on; `lock().unwrap_or_else(PoisonError::into_inner)` carries on, which is fine when every method leaves the cache consistent.
- **Contention.** One lock means one operation at a time. Production caches split the keys into shards, each with its own lock.

The compiler checks the threading rules: `Arc<ThreadSafeCache<C>>` can only be sent to another thread if `ThreadSafeCache<C>` is `Send + Sync`, which with a `Mutex` inside means `C: Send`. A cache built from `Rc` isn't, and the program won't compile.

## Beyond the Classics

Real caches use smarter policies. `moka`, a widely used concurrent cache for Rust inspired by Java's Caffeine, defaults to TinyLFU: LRU decides what to evict, and a compact estimate of how often each key is used decides whether a new entry is worth admitting at all. Recent research found that simple FIFO-based designs, like S3-FIFO (2023) and SIEVE (2024), match or beat LRU on real web traffic while needing less bookkeeping.

## Coming from Go

If you solved this challenge in the Go track:

- **Linked lists:** Go's `container/list` is a pointer-based doubly linked list, and `map[string]*list.Element` is the classic Go LRU. Pointers like that need `unsafe` in Rust; indexes into a `Vec` are the safe equivalent.
- **Read locks:** the Go version suggests `sync.RWMutex` for better read performance, but an LRU `Get` moves list elements, so taking only the read lock there is a data race. Rust's types make the same mistake a compile error: `RwLock::read` hands out `&C`, and `Cache::get` needs `&mut C`.
- **Values:** `interface{}` values and a `nil` that's both "missing" and "stored nil" become a generic `V` and `Option`. A stored `None` comes back as `Some(&None)`, and a miss is `None`.
- **Interfaces:** Go's `Cache` interface becomes a trait, and `NewCache(policy, capacity) Cache` returns a `Box<dyn Cache<...>>`.

## Further Reading

- [The Rust Book: Using Trait Objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html) and [Advanced Traits](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html), on associated types
- [`std::sync::Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html), including poisoning
- [Learning Rust With Entirely Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/)
- [An O(1) algorithm for implementing the LFU cache eviction scheme](https://arxiv.org/abs/2110.11602), Shah, Mitra and Matani
- [The `moka` crate](https://docs.rs/moka) and [the `lru` crate](https://docs.rs/lru)
