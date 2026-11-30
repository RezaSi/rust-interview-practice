use std::collections::BTreeMap;
use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use tokio::task::JoinHandle;

// ---------------------------------------------------------------------------
// An actor
// ---------------------------------------------------------------------------

/// A handle to a counter actor: a task that owns a map of counts and changes
/// it only in response to messages. Clones talk to the same actor.
#[derive(Clone)]
pub struct CounterHandle {
    // Replace `_todo` with the fields your handle needs.
    _todo: (),
}

impl CounterHandle {
    /// Starts the actor and returns a handle to it, plus the actor's task.
    /// The actor stops once every handle has been dropped.
    pub fn spawn() -> (CounterHandle, JoinHandle<()>) {
        todo!("start the counter actor")
    }

    /// Adds `by` to the count for `key`.
    pub async fn increment(&self, key: &str, by: u64) {
        todo!("ask the actor to add {by} to {key:?}")
    }

    /// The current count for `key`, 0 if it was never incremented.
    pub async fn get(&self, key: &str) -> u64 {
        todo!("ask the actor for the count of {key:?}")
    }

    /// Every count, in key order.
    pub async fn snapshot(&self) -> BTreeMap<String, u64> {
        todo!("ask the actor for all counts")
    }
}

// ---------------------------------------------------------------------------
// A worker pipeline
// ---------------------------------------------------------------------------

/// The work each item goes through. The tests use fakes that take a set
/// amount of time.
pub trait Processor: Send + Sync + 'static {
    fn process(&self, item: &str) -> impl Future<Output = usize> + Send;
}

/// Processes every item with exactly `workers` worker tasks, which take items
/// from a channel that holds at most `workers` of them, and returns the
/// results in the order of `items`. `workers` is at least 1.
pub async fn process_all<P: Processor>(
    _processor: Arc<P>,
    items: Vec<String>,
    workers: usize,
) -> Vec<usize> {
    todo!("process {} items with {workers} workers", items.len())
}

// ---------------------------------------------------------------------------
// A broadcast topic
// ---------------------------------------------------------------------------

/// The subscriber fell behind and this many events were dropped before it
/// could read them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Missed(pub u64);

/// Delivers every published event to every current subscriber. A subscriber
/// can fall `capacity` events behind without losing any.
pub struct Topic<T> {
    // Replace `_todo` with the fields your topic needs.
    _todo: PhantomData<T>,
}

impl<T: Clone + Send + 'static> Topic<T> {
    /// `capacity` is at least 1.
    pub fn new(capacity: usize) -> Self {
        todo!("create a topic that keeps up to {capacity} events per subscriber")
    }

    /// Sends `event` to every current subscriber and returns how many there
    /// are. Nobody receives events published before they subscribed.
    pub fn publish(&self, _event: T) -> usize {
        todo!("publish an event")
    }

    pub fn subscribe(&self) -> Subscription<T> {
        todo!("subscribe to the topic")
    }
}

/// One subscriber's view of a topic.
pub struct Subscription<T> {
    // Replace `_todo` with the fields your subscription needs.
    _todo: PhantomData<T>,
}

impl<T: Clone + Send + 'static> Subscription<T> {
    /// The next event. If this subscriber fell behind, it first gets
    /// `Err(Missed(n))` with the number of events it lost, then carries on
    /// with the oldest event still kept. `None` once the topic has been
    /// dropped and every remaining event has been read.
    pub async fn next(&mut self) -> Option<Result<T, Missed>> {
        todo!("wait for the next event")
    }
}
