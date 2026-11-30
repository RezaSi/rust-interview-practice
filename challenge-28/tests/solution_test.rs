use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use challenge_28::{Cache, FifoCache, LfuCache, LruCache, Policy, ThreadSafeCache, new_cache};

thread_local! {
    static LIVE_BYTES: Cell<isize> = const { Cell::new(0) };
}

fn track(delta: isize) {
    let _ = LIVE_BYTES.try_with(|bytes| bytes.set(bytes.get() + delta));
}

/// Keeps a per-thread count of the heap bytes in use, so the tests can tell a
/// cache that reuses its memory from one that keeps growing.
struct TrackingAllocator;

// SAFETY: every call is forwarded unchanged to the system allocator; the only
// extra work is updating a thread-local counter, which doesn't allocate.
unsafe impl GlobalAlloc for TrackingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        track(layout.size() as isize);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        track(-(layout.size() as isize));
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        track(new_size as isize - layout.size() as isize);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: TrackingAllocator = TrackingAllocator;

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

/// The capacity `churn` expects.
const ROOM: u64 = 100_000;

/// Fills a cache with room for 100,000 entries four times over (300,000
/// evictions), then runs 100,000 rounds of: read a cached key, read a key
/// that's long gone, remove a cached key, add a new one. The keys are picked
/// in a scattered order, so a cache that finds entries by searching a list
/// takes billions of steps whichever end it searches from. With O(1) or
/// O(log n) operations it takes well under a second.
fn churn(cache: &mut dyn Cache<Key = u64, Value = u64>) -> (usize, f64) {
    for key in 0..4 * ROOM {
        cache.put(key, key);
    }
    // 3 * ROOM..4 * ROOM is cached now. 7,919 is prime, so i * 7,919 % ROOM
    // visits every offset once, out of order.
    for i in 0..ROOM {
        let cached = 3 * ROOM + i * 7_919 % ROOM;
        assert!(cache.get(&cached).is_some(), "{cached} should be cached");
        assert!(cache.get(&i).is_none(), "{i} should have been evicted");
        assert_eq!(cache.remove(&cached), Some(cached));
        cache.put(4 * ROOM + i, 4 * ROOM + i);
    }
    (cache.len(), cache.hit_rate())
}

/// How many bytes a cache with room for 10 entries keeps after 200,000 rounds
/// of adding, reading and removing a key.
fn memory_growth(cache: &mut dyn Cache<Key = u64, Value = u64>) -> isize {
    for key in 0..10 {
        cache.put(key, key);
    }
    let before = LIVE_BYTES.with(Cell::get);
    for key in 10..200_010 {
        cache.put(key, key);
        cache.get(&key);
        cache.get(&key);
        cache.remove(&key);
    }
    LIVE_BYTES.with(Cell::get) - before
}

const MEMORY_LIMIT: isize = 64 * 1024;

/// A cache without a size limit, to test `ThreadSafeCache` on its own.
#[derive(Default)]
struct MapCache {
    map: HashMap<String, usize>,
    hits: u64,
    gets: u64,
}

impl Cache for MapCache {
    type Key = String;
    type Value = usize;

    fn get(&mut self, key: &String) -> Option<&usize> {
        self.gets += 1;
        let value = self.map.get(key);
        if value.is_some() {
            self.hits += 1;
        }
        value
    }

    fn put(&mut self, key: String, value: usize) {
        self.map.insert(key, value);
    }

    fn remove(&mut self, key: &String) -> Option<usize> {
        self.map.remove(key)
    }

    fn clear(&mut self) {
        self.map.clear();
    }

    fn len(&self) -> usize {
        self.map.len()
    }

    fn capacity(&self) -> usize {
        usize::MAX
    }

    fn hit_rate(&self) -> f64 {
        if self.gets == 0 {
            0.0
        } else {
            self.hits as f64 / self.gets as f64
        }
    }
}

#[test]
fn lru_evicts_the_least_recently_used() {
    let mut cache = LruCache::new(2);
    assert_eq!((cache.len(), cache.capacity()), (0, 2));
    assert!(cache.is_empty());
    cache.put("a", 1);
    cache.put("b", 2);
    assert_eq!(cache.get(&"a"), Some(&1));
    cache.put("c", 3);
    assert_eq!(cache.get(&"b"), None, "b was the least recently used");
    assert_eq!(cache.get(&"a"), Some(&1));
    assert_eq!(cache.get(&"c"), Some(&3));
    assert_eq!(cache.len(), 2);
}

#[test]
fn lru_put_updates_and_refreshes() {
    let mut cache = LruCache::new(2);
    cache.put("a", 1);
    cache.put("b", 2);
    cache.put("a", 10);
    assert_eq!(cache.len(), 2, "updating a key doesn't add an entry");
    cache.put("c", 3);
    assert_eq!(cache.get(&"b"), None, "updating a used it, so b was older");
    assert_eq!(cache.get(&"a"), Some(&10));
}

#[test]
fn lru_remove_and_clear() {
    let mut cache = LruCache::new(3);
    cache.put("a", 1);
    cache.put("b", 2);
    cache.put("c", 3);
    assert_eq!(cache.remove(&"b"), Some(2));
    assert_eq!(cache.remove(&"b"), None);
    assert_eq!(cache.len(), 2);
    cache.put("d", 4);
    cache.put("e", 5);
    assert_eq!(cache.get(&"a"), None, "a was the least recently used");
    assert_eq!(cache.get(&"c"), Some(&3));
    cache.clear();
    assert!(cache.is_empty());
    assert_eq!(cache.capacity(), 3);
    cache.put("f", 6);
    assert_eq!(cache.get(&"f"), Some(&6));
}

#[test]
fn lru_with_room_for_zero_or_one() {
    let mut cache = LruCache::new(0);
    cache.put("a", 1);
    assert_eq!(cache.get(&"a"), None, "a cache with no room keeps nothing");
    assert_eq!(cache.len(), 0);

    let mut cache = LruCache::new(1);
    cache.put("a", 1);
    cache.put("b", 2);
    assert_eq!(cache.get(&"a"), None);
    assert_eq!(cache.get(&"b"), Some(&2));
}

#[test]
fn lru_operations_are_fast() {
    let (len, hit_rate) = finishes_within(5, "800,000 operations on LruCache", || {
        churn(&mut LruCache::new(ROOM as usize))
    });
    assert_eq!(len, 100_000);
    assert_eq!(hit_rate, 0.5);
}

#[test]
fn lru_memory_stays_bounded() {
    let growth = memory_growth(&mut LruCache::new(10));
    assert!(
        growth < MEMORY_LIMIT,
        "LruCache holds at most 10 entries, but its memory grew by {growth} bytes over 200,000 rounds of adding and removing a key"
    );
}

#[test]
fn lfu_evicts_the_least_frequently_used() {
    let mut cache = LfuCache::new(2);
    assert_eq!((cache.len(), cache.capacity()), (0, 2));
    cache.put("a", 1);
    cache.put("b", 2);
    cache.get(&"a");
    cache.get(&"a");
    cache.put("c", 3);
    assert_eq!(cache.get(&"b"), None, "b was used the fewest times");
    assert_eq!(cache.get(&"a"), Some(&1));
    assert_eq!(cache.get(&"c"), Some(&3));

    let mut cache = LfuCache::new(0);
    cache.put("a", 1);
    assert_eq!(cache.get(&"a"), None, "a cache with no room keeps nothing");
}

#[test]
fn lfu_breaks_ties_by_least_recent_use() {
    let mut cache = LfuCache::new(2);
    cache.put("a", 1);
    cache.put("b", 2);
    cache.put("c", 3);
    assert_eq!(
        cache.get(&"a"),
        None,
        "a and b were used once, a less recently"
    );

    // b was added after a but used before it, so recency and the order they
    // were added in disagree about which of the two should go.
    let mut cache = LfuCache::new(2);
    cache.put("a", 1);
    cache.put("b", 2);
    cache.get(&"b");
    cache.get(&"a");
    cache.put("c", 3);
    assert_eq!(
        cache.get(&"b"),
        None,
        "a and b were used twice, b less recently"
    );
    assert_eq!(cache.get(&"a"), Some(&1));
    cache.put("d", 4);
    assert_eq!(cache.get(&"c"), None, "c was used once, fewer times than a");
    assert_eq!(cache.get(&"d"), Some(&4));
}

#[test]
fn lfu_put_counts_as_a_use() {
    let mut cache = LfuCache::new(2);
    cache.put("a", 1);
    cache.put("b", 2);
    cache.get(&"b");
    cache.put("a", 10);
    assert_eq!(cache.len(), 2, "updating a key doesn't add an entry");
    cache.put("c", 3);
    assert_eq!(
        cache.get(&"b"),
        None,
        "a and b were used twice each, b less recently"
    );
    assert_eq!(cache.get(&"a"), Some(&10));
}

#[test]
fn lfu_forgets_the_count_of_removed_keys() {
    let mut cache = LfuCache::new(2);
    cache.put("a", 1);
    for _ in 0..5 {
        cache.get(&"a");
    }
    assert_eq!(cache.remove(&"a"), Some(1));
    cache.put("a", 2);
    cache.put("b", 3);
    cache.get(&"b");
    cache.put("c", 4);
    assert_eq!(
        cache.get(&"a"),
        None,
        "a came back with one use, fewer than b's two"
    );
    assert_eq!(cache.get(&"b"), Some(&3));
    cache.clear();
    assert!(cache.is_empty());
}

#[test]
fn lfu_operations_are_fast() {
    let (len, hit_rate) = finishes_within(5, "800,000 operations on LfuCache", || {
        churn(&mut LfuCache::new(ROOM as usize))
    });
    assert_eq!(len, 100_000);
    assert_eq!(hit_rate, 0.5);
}

#[test]
fn lfu_memory_stays_bounded() {
    let growth = memory_growth(&mut LfuCache::new(10));
    assert!(
        growth < MEMORY_LIMIT,
        "LfuCache holds at most 10 entries, but its memory grew by {growth} bytes over 200,000 rounds of adding and removing a key"
    );
}

#[test]
fn fifo_evicts_the_oldest_entry() {
    let mut cache = FifoCache::new(2);
    assert_eq!((cache.len(), cache.capacity()), (0, 2));
    cache.put("a", 1);
    cache.put("b", 2);
    assert_eq!(cache.get(&"a"), Some(&1));
    cache.put("c", 3);
    assert_eq!(
        cache.get(&"a"),
        None,
        "a was added first; using it doesn't matter"
    );
    assert_eq!(cache.get(&"b"), Some(&2));
    assert_eq!(cache.get(&"c"), Some(&3));

    let mut cache = FifoCache::new(0);
    cache.put("a", 1);
    assert_eq!(cache.get(&"a"), None, "a cache with no room keeps nothing");
}

#[test]
fn fifo_updates_keep_their_place() {
    let mut cache = FifoCache::new(2);
    cache.put("a", 1);
    cache.put("b", 2);
    cache.put("a", 10);
    assert_eq!(cache.len(), 2, "updating a key doesn't add an entry");
    cache.put("c", 3);
    assert_eq!(cache.get(&"a"), None, "a is still the oldest entry");
    assert_eq!(cache.get(&"b"), Some(&2));
}

#[test]
fn fifo_removed_keys_start_over() {
    let mut cache = FifoCache::new(2);
    cache.put("a", 1);
    cache.put("b", 2);
    assert_eq!(cache.remove(&"a"), Some(1));
    assert_eq!(cache.remove(&"a"), None);
    cache.put("a", 3);
    cache.put("c", 4);
    assert_eq!(cache.get(&"b"), None, "a was added again after b");
    assert_eq!(cache.get(&"a"), Some(&3));
    assert_eq!(cache.get(&"c"), Some(&4));
    cache.clear();
    assert!(cache.is_empty());
}

#[test]
fn fifo_operations_are_fast() {
    let (len, hit_rate) = finishes_within(5, "800,000 operations on FifoCache", || {
        churn(&mut FifoCache::new(ROOM as usize))
    });
    assert_eq!(len, 100_000);
    assert_eq!(hit_rate, 0.5);
}

#[test]
fn fifo_memory_stays_bounded() {
    let growth = memory_growth(&mut FifoCache::new(10));
    assert!(
        growth < MEMORY_LIMIT,
        "FifoCache holds at most 10 entries, but its memory grew by {growth} bytes over 200,000 rounds of adding and removing a key"
    );
}

#[test]
fn hit_rate_counts_gets() {
    let mut cache = LruCache::new(2);
    assert_eq!(cache.hit_rate(), 0.0, "no gets yet");
    cache.put("a", 1);
    cache.put("b", 2);
    assert_eq!(cache.hit_rate(), 0.0, "puts don't count");
    assert_eq!(cache.get(&"c"), None);
    assert_eq!(cache.hit_rate(), 0.0);
    assert_eq!(cache.get(&"a"), Some(&1));
    assert_eq!(cache.hit_rate(), 0.5);
    assert_eq!(cache.get(&"b"), Some(&2));
    assert!((cache.hit_rate() - 2.0 / 3.0).abs() < 1e-9);
    cache.clear();
    assert!(
        (cache.hit_rate() - 2.0 / 3.0).abs() < 1e-9,
        "clear keeps the counts"
    );
    assert_eq!(cache.get(&"a"), None);
    assert_eq!(cache.hit_rate(), 0.5);
}

#[test]
fn keys_and_values_can_be_any_type() {
    let mut cache: LruCache<String, Option<i32>> = LruCache::new(3);
    cache.put(String::new(), Some(1));
    cache.put(String::from("nothing"), None);
    assert_eq!(cache.get(&String::new()), Some(&Some(1)));
    assert_eq!(
        cache.get(&String::from("nothing")),
        Some(&None),
        "a stored None is still a hit"
    );
    assert_eq!(cache.get(&String::from("missing")), None);

    let mut cache = FifoCache::new(2);
    cache.put((1, 'a'), vec!["x"]);
    assert_eq!(cache.get(&(1, 'a')), Some(&vec!["x"]));

    let mut cache = LfuCache::new(1);
    cache.put(7_u8, String::from("seven"));
    assert_eq!(cache.remove(&7), Some(String::from("seven")));
}

#[test]
fn new_cache_picks_the_policy() {
    // After these steps, each policy evicts a different key: LRU drops b, the
    // least recently used; LFU drops c, used only once; FIFO drops a, the
    // first one added.
    for (policy, evicted) in [(Policy::Lru, "b"), (Policy::Lfu, "c"), (Policy::Fifo, "a")] {
        let mut cache = new_cache(policy, 3);
        cache.put("a", 1);
        cache.put("b", 2);
        cache.get(&"b");
        cache.put("c", 3);
        cache.get(&"a");
        cache.get(&"a");
        cache.put("d", 4);
        assert_eq!((cache.len(), cache.capacity()), (3, 3), "{policy:?}");
        for key in ["a", "b", "c", "d"] {
            assert_eq!(
                cache.get(&key).is_some(),
                key != evicted,
                "{policy:?} cache: should {key} still be there?"
            );
        }
    }
}

#[test]
fn thread_safe_cache_can_be_shared_between_threads() {
    let cache = Arc::new(ThreadSafeCache::new(MapCache::default()));
    let workers: Vec<_> = (0..8)
        .map(|worker| {
            let cache = Arc::clone(&cache);
            thread::spawn(move || {
                for i in 0..500 {
                    let key = format!("{worker}-{i}");
                    cache.put(key.clone(), i);
                    assert_eq!(cache.get(&key), Some(i));
                }
            })
        })
        .collect();
    for worker in workers {
        worker.join().expect("a worker thread panicked");
    }
    assert_eq!(cache.len(), 4_000, "no update may get lost");
    assert_eq!(cache.hit_rate(), 1.0);
    assert_eq!(cache.remove(&String::from("3-7")), Some(7));
    assert_eq!(cache.capacity(), usize::MAX);
    cache.clear();
    assert!(cache.is_empty());
}

#[test]
fn thread_safe_cache_keeps_the_wrapped_policy() {
    let cache = ThreadSafeCache::new(LruCache::new(2));
    cache.put("a", vec![1]);
    cache.put("b", vec![2]);
    assert_eq!(cache.get(&"a"), Some(vec![1]));
    cache.put("c", vec![3]);
    assert_eq!(cache.get(&"b"), None, "b was the least recently used");
    assert_eq!((cache.len(), cache.capacity()), (2, 2));
    assert_eq!(cache.hit_rate(), 0.5);
}
