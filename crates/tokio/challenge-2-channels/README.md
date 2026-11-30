[View the Scoreboard](SCOREBOARD.md)

# Tokio Challenge 2: Channels

Tasks can share state through a mutex, but async Rust code more often gives the state to one task and talks to it over channels. In this challenge you'll build three things most async services have somewhere: an actor that owns a map of counters, a fixed number of workers pulling items from a bounded queue, and a topic that broadcasts events to every subscriber.

## Challenge Requirements

- **`CounterHandle`** is a handle to an actor: a task that owns a map of counts and changes it only when a message asks it to. `CounterHandle::spawn` starts the actor and returns a handle along with the actor's `JoinHandle`. Every clone of a handle talks to the same actor.
  - `increment(key, by)` adds `by` to the count for `key`.
  - `get(key)` returns the count for `key`, or 0 if it was never incremented.
  - `snapshot()` returns every count, in key order.
  - Once every handle has been dropped, the actor's task ends.
- **`process_all`** processes every item with exactly `workers` worker tasks, which take items from a channel that holds at most `workers` items, and returns the results in the order of `items`. Ten items that take 100 ms each, with 3 workers, are done after 400 ms: four rounds, never more than 3 items at a time.
- **`Topic`** delivers every published event to every current subscriber.
  - `publish(event)` returns how many subscribers it reached. Nobody receives events published before they subscribed.
  - `subscribe()` returns a `Subscription`, whose `next()` waits for the next event.
  - A subscriber can fall `capacity` events behind without losing any. Past that, the oldest events it hasn't read are dropped, and its next call to `next()` returns `Err(Missed(n))` with how many it lost. After that it carries on with the oldest event still kept.
  - Once the topic has been dropped and a subscriber has read every event left, `next()` returns `None`.

## Types and Function Signatures

```rust
#[derive(Clone)]
pub struct CounterHandle { /* your fields */ }

impl CounterHandle {
    pub fn spawn() -> (CounterHandle, JoinHandle<()>);
    pub async fn increment(&self, key: &str, by: u64);
    pub async fn get(&self, key: &str) -> u64;
    pub async fn snapshot(&self) -> BTreeMap<String, u64>;
}

pub trait Processor: Send + Sync + 'static {
    fn process(&self, item: &str) -> impl Future<Output = usize> + Send;
}

pub async fn process_all<P: Processor>(processor: Arc<P>, items: Vec<String>, workers: usize) -> Vec<usize>;

pub struct Missed(pub u64);

pub struct Topic<T> { /* your fields */ }

impl<T: Clone + Send + 'static> Topic<T> {
    pub fn new(capacity: usize) -> Self;
    pub fn publish(&self, event: T) -> usize;
    pub fn subscribe(&self) -> Subscription<T>;
}

pub struct Subscription<T> { /* your fields */ }

impl<T: Clone + Send + 'static> Subscription<T> {
    pub async fn next(&mut self) -> Option<Result<T, Missed>>;
}
```

`workers` and `capacity` are at least 1.

## Sample Usage

```rust
let (counter, _actor) = CounterHandle::spawn();
counter.increment("requests", 1).await;
let total = counter.get("requests").await; // 1

let sizes = process_all(Arc::new(Resizer), image_paths, 4).await;

let topic = Topic::new(16);
let mut events = topic.subscribe();
tokio::spawn(async move {
    while let Some(event) = events.next().await {
        match event {
            Ok(event) => println!("{event}"),
            Err(Missed(n)) => println!("missed {n} events"),
        }
    }
});
topic.publish("deployed");
```

## Testing Requirements

Your solution must pass tests for:

- the counter adding up, returning 0 for keys it has never seen, and returning a snapshot in key order
- the counter serving many tasks at once on a multi-threaded runtime
- the actor's task ending once every handle has been dropped
- `process_all` working on up to `workers` items at a time, never more, and finishing as soon as that many workers can
- `process_all` returning the results in input order, with one worker, with more workers than items, and with no items
- every subscriber getting every event, and late subscribers not getting the events published before they subscribed
- a subscriber that fell behind getting `Err(Missed(n))`, then the oldest event still kept
- subscriptions ending once the topic is dropped and the remaining events have been read

Most tests run with Tokio's clock paused, so a 100 ms item takes no real time and the tests can check exact timings. A call that never returns, such as one waiting for a reply that never comes, or two tasks each waiting on a channel the other should fill, fails its test with a message saying what never finished. Each test also runs on a thread of its own and fails after 10 seconds if it's still going, so a loop that never awaits can't hang the whole run.

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh crates/tokio/challenge-2-channels` from the repository root. It copies the starter code to `crates/tokio/challenge-2-channels/submissions/<your-username>/solution.rs`.
- **Implement** the counter actor, `process_all` and the topic.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd crates/tokio/challenge-2-channels/submissions/<your-username>
cargo test
```

Or from the challenge's directory:

```bash
./run_tests.sh <your-username>
```

The first build compiles Tokio, which takes a minute. Later runs only recompile your code.
