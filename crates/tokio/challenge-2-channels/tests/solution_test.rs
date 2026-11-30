use std::collections::BTreeMap;
use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use tokio::runtime::{Builder, Runtime};
use tokio::time::Instant;
use tokio_challenge_2::{CounterHandle, Missed, Processor, Topic, process_all};

fn ms(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

/// A single-threaded runtime with Tokio's clock paused: sleeps and timeouts
/// don't wait in real time, the clock jumps to the next timer whenever every
/// task is waiting.
fn paused() -> Runtime {
    Builder::new_current_thread()
        .enable_all()
        .start_paused(true)
        .build()
        .expect("a runtime")
}

fn multi_threaded() -> Runtime {
    Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .expect("a runtime")
}

/// Runs an async test on a runtime of its own, on a thread of its own, and
/// fails it if it's still running after 10 real seconds. Code that loops
/// without ever awaiting can't be stopped by a timeout inside the runtime, so
/// without this it would hang the whole test run.
fn run_test(runtime: fn() -> Runtime, test: impl Future<Output = ()> + Send + 'static) {
    let (done_tx, done_rx) = mpsc::channel();
    thread::spawn(move || {
        runtime().block_on(test);
        let _ = done_tx.send(());
    });
    match done_rx.recv_timeout(Duration::from_secs(10)) {
        Ok(()) => {}
        Err(RecvTimeoutError::Disconnected) => {
            panic!("the test failed; the reason is printed above")
        }
        Err(RecvTimeoutError::Timeout) => {
            panic!(
                "the test was still running after 10 seconds; is something looping without awaiting?"
            )
        }
    }
}

/// Fails the test, instead of hanging it, if `future` doesn't finish within
/// 5 seconds. With the clock paused, that's immediately whenever nothing else
/// can make progress.
async fn within<T>(what: &str, future: impl Future<Output = T>) -> T {
    match tokio::time::timeout(Duration::from_secs(5), future).await {
        Ok(value) => value,
        Err(_) => panic!("{what} never finished"),
    }
}

/// Each item takes `millis_per_byte` per byte of its length, and the result
/// is the length. Counts how many items are being processed at once.
struct FakeProcessor {
    millis_per_byte: u64,
    in_flight: AtomicUsize,
    most_at_once: AtomicUsize,
}

impl FakeProcessor {
    fn new(millis_per_byte: u64) -> Arc<Self> {
        Arc::new(Self {
            millis_per_byte,
            in_flight: AtomicUsize::new(0),
            most_at_once: AtomicUsize::new(0),
        })
    }

    fn most_at_once(&self) -> usize {
        self.most_at_once.load(Ordering::SeqCst)
    }
}

impl Processor for FakeProcessor {
    fn process(&self, item: &str) -> impl Future<Output = usize> + Send {
        let len = item.len();
        async move {
            let now = self.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
            self.most_at_once.fetch_max(now, Ordering::SeqCst);
            tokio::time::sleep(ms(self.millis_per_byte * len as u64)).await;
            self.in_flight.fetch_sub(1, Ordering::SeqCst);
            len
        }
    }
}

fn items(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| word.to_string()).collect()
}

#[test]
fn counter_counts() {
    run_test(paused, async {
        let (counter, _actor) = CounterHandle::spawn();
        within("increment", counter.increment("apples", 2)).await;
        within("increment", counter.increment("apples", 3)).await;
        within("increment", counter.increment("pears", 1)).await;
        assert_eq!(within("get", counter.get("apples")).await, 5);
        assert_eq!(within("get", counter.get("pears")).await, 1);
        assert_eq!(within("get", counter.get("plums")).await, 0);
        assert_eq!(
            within("snapshot", counter.snapshot()).await,
            BTreeMap::from([(String::from("apples"), 5), (String::from("pears"), 1)])
        );
    });
}

#[test]
fn counter_serves_many_tasks_at_once() {
    run_test(multi_threaded, async {
        let (counter, _actor) = CounterHandle::spawn();
        let tasks: Vec<_> = (0..10)
            .map(|_| {
                let counter = counter.clone();
                tokio::spawn(async move {
                    for _ in 0..100 {
                        within("increment", counter.increment("hits", 1)).await;
                    }
                })
            })
            .collect();
        for task in tasks {
            task.await.expect("a task panicked");
        }
        assert_eq!(within("get", counter.get("hits")).await, 1_000);
    });
}

#[test]
fn counter_stops_once_every_handle_is_gone() {
    run_test(paused, async {
        let actor = {
            let (counter, actor) = CounterHandle::spawn();
            let copy = counter.clone();
            within("increment", copy.increment("x", 1)).await;
            actor
            // Both handles are dropped here.
        };
        let stopped = tokio::time::timeout(Duration::from_secs(1), actor).await;
        assert!(
            matches!(stopped, Ok(Ok(()))),
            "the actor should stop once nobody can send it anything"
        );
    });
}

#[test]
fn process_all_uses_exactly_the_given_number_of_workers() {
    run_test(paused, async {
        // Ten 10-byte items at 10 ms per byte: 100 ms each. Three workers
        // need four rounds.
        let processor = FakeProcessor::new(10);
        let work = items(&["abcdefghij"; 10]);
        let start = Instant::now();
        let results = within("process_all", process_all(Arc::clone(&processor), work, 3)).await;
        assert_eq!(results, [10; 10]);
        assert_eq!(
            processor.most_at_once(),
            3,
            "items processed at the same time"
        );
        assert_eq!(start.elapsed(), ms(400));
    });
}

#[test]
fn process_all_keeps_the_input_order() {
    run_test(paused, async {
        let processor = FakeProcessor::new(10);
        let work = items(&["a-long-item", "b", "medium", "", "xy"]);
        let results = within("process_all", process_all(processor, work, 2)).await;
        assert_eq!(results, [11, 1, 6, 0, 2]);
    });
}

#[test]
fn process_all_with_one_worker_is_one_at_a_time() {
    run_test(paused, async {
        let processor = FakeProcessor::new(10);
        let start = Instant::now();
        let work = items(&["aa", "bbb", "c"]);
        let results = within("process_all", process_all(Arc::clone(&processor), work, 1)).await;
        assert_eq!(results, [2, 3, 1]);
        assert_eq!(processor.most_at_once(), 1);
        assert_eq!(start.elapsed(), ms(60));
    });
}

#[test]
fn process_all_with_more_workers_than_items() {
    run_test(paused, async {
        let processor = FakeProcessor::new(10);
        let start = Instant::now();
        let work = items(&["aaaa", "bb"]);
        let results = within("process_all", process_all(Arc::clone(&processor), work, 8)).await;
        assert_eq!(results, [4, 2]);
        assert_eq!(start.elapsed(), ms(40));
        let empty = within("process_all", process_all(processor, Vec::new(), 3)).await;
        assert!(empty.is_empty());
    });
}

#[test]
fn topic_delivers_to_every_subscriber() {
    run_test(paused, async {
        let topic = Topic::new(8);
        assert_eq!(topic.publish("nobody hears this"), 0);
        let mut first = topic.subscribe();
        let mut second = topic.subscribe();
        assert_eq!(topic.publish("hello"), 2);
        assert_eq!(within("next", first.next()).await, Some(Ok("hello")));
        assert_eq!(within("next", second.next()).await, Some(Ok("hello")));
    });
}

#[test]
fn late_subscribers_miss_earlier_events() {
    run_test(paused, async {
        let topic = Topic::new(8);
        let mut early = topic.subscribe();
        topic.publish(1);
        let mut late = topic.subscribe();
        topic.publish(2);
        assert_eq!(within("next", early.next()).await, Some(Ok(1)));
        assert_eq!(within("next", early.next()).await, Some(Ok(2)));
        assert_eq!(within("next", late.next()).await, Some(Ok(2)));
    });
}

#[test]
fn slow_subscribers_learn_what_they_missed() {
    run_test(paused, async {
        let topic = Topic::new(2);
        let mut slow = topic.subscribe();
        for event in 1..=5 {
            topic.publish(event);
        }
        assert_eq!(within("next", slow.next()).await, Some(Err(Missed(3))));
        assert_eq!(within("next", slow.next()).await, Some(Ok(4)));
        assert_eq!(within("next", slow.next()).await, Some(Ok(5)));
    });
}

#[test]
fn subscriptions_end_when_the_topic_is_gone() {
    run_test(paused, async {
        let mut subscription = {
            let topic = Topic::new(4);
            let subscription = topic.subscribe();
            topic.publish(String::from("last words"));
            subscription
            // The topic is dropped here.
        };
        assert_eq!(
            within("next", subscription.next()).await,
            Some(Ok(String::from("last words"))),
            "events already published are still delivered"
        );
        assert_eq!(within("next", subscription.next()).await, None);
    });
}
