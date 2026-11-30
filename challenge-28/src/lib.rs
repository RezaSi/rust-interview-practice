use std::hash::Hash;
use std::marker::PhantomData;

/// What every cache can do, whatever its eviction policy.
pub trait Cache {
    type Key;
    type Value;

    /// Looks up `key` and counts a hit or a miss. A hit counts as a use of
    /// the key for the eviction policy.
    fn get(&mut self, key: &Self::Key) -> Option<&Self::Value>;

    /// Stores `value` under `key`. If `key` is new and the cache is full, one
    /// entry is evicted first, chosen by the cache's policy.
    fn put(&mut self, key: Self::Key, value: Self::Value);

    /// Removes `key`, returning its value if it was there.
    fn remove(&mut self, key: &Self::Key) -> Option<Self::Value>;

    /// Removes every entry. The hit and miss counts stay.
    fn clear(&mut self);

    fn len(&self) -> usize;

    fn capacity(&self) -> usize;

    /// Hits divided by `get` calls, or 0.0 before the first `get`.
    fn hit_rate(&self) -> f64;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Evicts the entry that was used least recently.
pub struct LruCache<K, V> {
    // Replace `_marker` with the fields your cache needs.
    _marker: PhantomData<(K, V)>,
}

impl<K: Hash + Eq + Clone, V> LruCache<K, V> {
    pub fn new(capacity: usize) -> Self {
        todo!("create an LRU cache for {capacity} entries")
    }
}

impl<K: Hash + Eq + Clone, V> Cache for LruCache<K, V> {
    type Key = K;
    type Value = V;

    fn get(&mut self, _key: &K) -> Option<&V> {
        todo!("look up a key in the LRU cache")
    }

    fn put(&mut self, _key: K, _value: V) {
        todo!("store an entry in the LRU cache")
    }

    fn remove(&mut self, _key: &K) -> Option<V> {
        todo!("remove an entry from the LRU cache")
    }

    fn clear(&mut self) {
        todo!("empty the LRU cache")
    }

    fn len(&self) -> usize {
        todo!("count the LRU cache's entries")
    }

    fn capacity(&self) -> usize {
        todo!("return the LRU cache's capacity")
    }

    fn hit_rate(&self) -> f64 {
        todo!("work out the LRU cache's hit rate")
    }
}

/// Evicts the entry that was used the fewest times, and of those, the one
/// used least recently.
pub struct LfuCache<K, V> {
    // Replace `_marker` with the fields your cache needs.
    _marker: PhantomData<(K, V)>,
}

impl<K: Hash + Eq + Clone, V> LfuCache<K, V> {
    pub fn new(capacity: usize) -> Self {
        todo!("create an LFU cache for {capacity} entries")
    }
}

impl<K: Hash + Eq + Clone, V> Cache for LfuCache<K, V> {
    type Key = K;
    type Value = V;

    fn get(&mut self, _key: &K) -> Option<&V> {
        todo!("look up a key in the LFU cache")
    }

    fn put(&mut self, _key: K, _value: V) {
        todo!("store an entry in the LFU cache")
    }

    fn remove(&mut self, _key: &K) -> Option<V> {
        todo!("remove an entry from the LFU cache")
    }

    fn clear(&mut self) {
        todo!("empty the LFU cache")
    }

    fn len(&self) -> usize {
        todo!("count the LFU cache's entries")
    }

    fn capacity(&self) -> usize {
        todo!("return the LFU cache's capacity")
    }

    fn hit_rate(&self) -> f64 {
        todo!("work out the LFU cache's hit rate")
    }
}

/// Evicts the entry that was added first, however it has been used since.
pub struct FifoCache<K, V> {
    // Replace `_marker` with the fields your cache needs.
    _marker: PhantomData<(K, V)>,
}

impl<K: Hash + Eq + Clone, V> FifoCache<K, V> {
    pub fn new(capacity: usize) -> Self {
        todo!("create a FIFO cache for {capacity} entries")
    }
}

impl<K: Hash + Eq + Clone, V> Cache for FifoCache<K, V> {
    type Key = K;
    type Value = V;

    fn get(&mut self, _key: &K) -> Option<&V> {
        todo!("look up a key in the FIFO cache")
    }

    fn put(&mut self, _key: K, _value: V) {
        todo!("store an entry in the FIFO cache")
    }

    fn remove(&mut self, _key: &K) -> Option<V> {
        todo!("remove an entry from the FIFO cache")
    }

    fn clear(&mut self) {
        todo!("empty the FIFO cache")
    }

    fn len(&self) -> usize {
        todo!("count the FIFO cache's entries")
    }

    fn capacity(&self) -> usize {
        todo!("return the FIFO cache's capacity")
    }

    fn hit_rate(&self) -> f64 {
        todo!("work out the FIFO cache's hit rate")
    }
}

/// Wraps any cache so that several threads can share it, for example
/// through an `Arc`.
pub struct ThreadSafeCache<C> {
    // Replace `_marker` with the fields the wrapper needs.
    _marker: PhantomData<C>,
}

impl<C: Cache> ThreadSafeCache<C> {
    pub fn new(_cache: C) -> Self {
        todo!("wrap a cache")
    }

    /// A copy of the value stored under `key`. It has to be a copy: a
    /// reference couldn't outlive the lock.
    pub fn get(&self, _key: &C::Key) -> Option<C::Value>
    where
        C::Value: Clone,
    {
        todo!("look up a key in the shared cache")
    }

    pub fn put(&self, _key: C::Key, _value: C::Value) {
        todo!("store an entry in the shared cache")
    }

    pub fn remove(&self, _key: &C::Key) -> Option<C::Value> {
        todo!("remove an entry from the shared cache")
    }

    pub fn clear(&self) {
        todo!("empty the shared cache")
    }

    pub fn len(&self) -> usize {
        todo!("count the shared cache's entries")
    }

    pub fn is_empty(&self) -> bool {
        todo!("check whether the shared cache is empty")
    }

    pub fn capacity(&self) -> usize {
        todo!("return the shared cache's capacity")
    }

    pub fn hit_rate(&self) -> f64 {
        todo!("work out the shared cache's hit rate")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    Lru,
    Lfu,
    Fifo,
}

/// A cache with the given eviction policy, chosen at runtime.
pub fn new_cache<K, V>(policy: Policy, capacity: usize) -> Box<dyn Cache<Key = K, Value = V>>
where
    K: Hash + Eq + Clone + 'static,
    V: 'static,
{
    todo!("create a {policy:?} cache for {capacity} entries")
}
