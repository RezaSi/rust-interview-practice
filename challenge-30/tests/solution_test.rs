use std::panic::{self, AssertUnwindSafe};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use challenge_30::ContextError::{Canceled, DeadlineExceeded};
use challenge_30::{CancelHandle, Context, ContextError, Interrupted, process_items};

/// Longer than any test should ever wait.
const LONG: Duration = Duration::from_secs(10);

fn ms(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

/// Runs `f` on another thread and gives it 5 seconds, so that a wait that
/// ignores the context fails the test instead of holding it up.
fn finishes_within_5s<T: Send + 'static>(what: &str, f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(f());
    });
    match rx.recv_timeout(Duration::from_secs(5)) {
        Ok(value) => value,
        Err(RecvTimeoutError::Timeout) => {
            panic!(
                "{what} was still waiting after 5 seconds; it should have noticed the context was done"
            )
        }
        Err(RecvTimeoutError::Disconnected) => panic!("{what} panicked"),
    }
}

fn sleep_within_5s(ctx: &Context, duration: Duration) -> Result<(), ContextError> {
    let ctx = ctx.clone();
    finishes_within_5s("Context::sleep", move || ctx.sleep(duration))
}

fn run_within_5s<T: Send + 'static>(
    ctx: &Context,
    task: impl FnOnce() -> T + Send + 'static,
) -> Result<T, ContextError> {
    let ctx = ctx.clone();
    finishes_within_5s("Context::run", move || ctx.run(task))
}

/// Cancels from another thread, `delay` from now.
fn cancel_later(handle: CancelHandle, delay: Duration) {
    thread::spawn(move || {
        thread::sleep(delay);
        handle.cancel();
    });
}

#[test]
fn background_is_never_done() {
    let ctx = Context::background();
    assert_eq!(ctx.err(), None);
    assert!(!ctx.is_done());
    assert_eq!(ctx.deadline(), None);
    let start = Instant::now();
    assert_eq!(sleep_within_5s(&ctx, ms(20)), Ok(()));
    assert!(start.elapsed() >= ms(20), "sleep returned early");
}

#[test]
fn cancel_marks_a_context_done() {
    let (ctx, handle) = Context::background().with_cancel();
    assert_eq!(ctx.err(), None);
    handle.cancel();
    assert_eq!(ctx.err(), Some(Canceled));
    assert!(ctx.is_done());
    assert!(ctx.clone().is_done(), "clones share their state");
    handle.cancel();
    assert_eq!(
        ctx.err(),
        Some(Canceled),
        "cancelling twice changes nothing"
    );
    assert_eq!(
        sleep_within_5s(&ctx, LONG),
        Err(Canceled),
        "a context that's done doesn't sleep"
    );

    let ctx = {
        let (ctx, _handle) = Context::background().with_cancel();
        ctx
    };
    assert_eq!(ctx.err(), None, "dropping a handle doesn't cancel");
}

#[test]
fn cancelling_reaches_every_descendant_and_nothing_else() {
    let root = Context::background();
    let (parent, cancel_parent) = root.with_cancel();
    let (child, _cancel_child) = parent.with_cancel();
    let grandchild = child.with_value(7_u8);
    let (sibling, _cancel_sibling) = root.with_cancel();
    cancel_parent.cancel();
    assert_eq!(parent.err(), Some(Canceled));
    assert_eq!(child.err(), Some(Canceled));
    assert_eq!(grandchild.err(), Some(Canceled));
    assert_eq!(root.err(), None, "cancelling never travels up");
    assert_eq!(sibling.err(), None);
}

#[test]
fn cancelling_a_child_leaves_its_parent_alone() {
    let (parent, _cancel_parent) = Context::background().with_cancel();
    let (child, cancel_child) = parent.with_cancel();
    cancel_child.cancel();
    assert!(child.is_done());
    assert_eq!(parent.err(), None);
}

#[test]
fn timeouts_expire() {
    let start = Instant::now();
    let (ctx, _cancel) = Context::background().with_timeout(ms(30));
    let deadline = ctx.deadline().expect("a timeout sets a deadline");
    assert!(deadline >= start + ms(30) && deadline <= Instant::now() + ms(30));
    assert_eq!(ctx.err(), None);
    assert_eq!(sleep_within_5s(&ctx, LONG), Err(DeadlineExceeded));
    assert!(start.elapsed() >= ms(30), "the deadline hadn't passed yet");
    assert_eq!(ctx.err(), Some(DeadlineExceeded));
}

#[test]
fn a_child_cannot_outlive_its_parents_deadline() {
    let (parent, _cancel_parent) = Context::background().with_timeout(ms(40));
    let (longer, _cancel_longer) = parent.with_timeout(LONG);
    assert_eq!(longer.deadline(), parent.deadline());
    let (shorter, _cancel_shorter) = parent.with_timeout(ms(5));
    assert!(shorter.deadline() < parent.deadline());
    assert_eq!(parent.with_value("x").deadline(), parent.deadline());
    assert_eq!(sleep_within_5s(&longer, LONG), Err(DeadlineExceeded));
}

#[test]
fn the_first_reason_sticks() {
    // A deadline that passed isn't turned into Canceled by a later cancel...
    let (parent, cancel_parent) = Context::background().with_cancel();
    let (child, _cancel_child) = parent.with_timeout(ms(20));
    assert_eq!(sleep_within_5s(&child, LONG), Err(DeadlineExceeded));
    cancel_parent.cancel();
    assert_eq!(child.err(), Some(DeadlineExceeded));

    // ...and a cancel isn't turned into DeadlineExceeded when the deadline
    // passes afterwards.
    let (ctx, cancel) = Context::background().with_timeout(ms(20));
    cancel.cancel();
    thread::sleep(ms(40));
    assert_eq!(ctx.err(), Some(Canceled));
}

#[test]
fn values_are_found_by_type() {
    #[derive(Debug, PartialEq)]
    struct UserId(u64);
    #[derive(Debug, PartialEq)]
    struct RequestId(String);

    let root = Context::background();
    let ctx = root
        .with_value(UserId(7))
        .with_value(RequestId(String::from("abc")));
    assert_eq!(ctx.value::<UserId>(), Some(&UserId(7)));
    assert_eq!(
        ctx.value::<RequestId>(),
        Some(&RequestId(String::from("abc")))
    );
    assert_eq!(ctx.value::<u64>(), None, "a UserId isn't a u64");
    assert_eq!(
        root.value::<UserId>(),
        None,
        "a parent doesn't see its children's values"
    );

    let (cancellable, _cancel) = ctx.with_cancel();
    assert_eq!(
        cancellable.value::<UserId>(),
        Some(&UserId(7)),
        "values reach through every kind of child"
    );
    let overridden = cancellable.with_value(UserId(8));
    assert_eq!(
        overridden.value::<UserId>(),
        Some(&UserId(8)),
        "the nearest value wins"
    );
    assert_eq!(ctx.value::<UserId>(), Some(&UserId(7)));
}

#[test]
fn sleep_wakes_up_when_canceled_from_another_thread() {
    let (ctx, cancel) = Context::background().with_cancel();
    let start = Instant::now();
    cancel_later(cancel, ms(20));
    assert_eq!(sleep_within_5s(&ctx, LONG), Err(Canceled));
    assert!(start.elapsed() >= ms(20));
}

#[test]
fn sleep_wakes_up_when_an_ancestor_is_canceled() {
    let (top, cancel_top) = Context::background().with_cancel();
    let (middle, _cancel_middle) = top.with_cancel();
    let bottom = middle.with_value(1_i32);
    let (leaf, _cancel_leaf) = bottom.with_timeout(LONG);
    cancel_later(cancel_top, ms(20));
    assert_eq!(sleep_within_5s(&leaf, LONG), Err(Canceled));
}

#[test]
fn run_returns_what_the_task_returns() {
    assert_eq!(run_within_5s(&Context::background(), || 6 * 7), Ok(42));
    let (ctx, _cancel) = Context::background().with_timeout(LONG);
    assert_eq!(
        run_within_5s(&ctx, || String::from("done")),
        Ok(String::from("done"))
    );
}

#[test]
fn run_stops_waiting_when_the_context_is_done() {
    let (ctx, _cancel) = Context::background().with_timeout(ms(30));
    let (release, blocked) = mpsc::channel::<()>();
    let start = Instant::now();
    assert_eq!(
        run_within_5s(&ctx, move || blocked.recv().is_ok()),
        Err(DeadlineExceeded)
    );
    assert!(start.elapsed() >= ms(30));
    // The task is still blocked; nothing could stop its thread. Let it end.
    let _ = release.send(());

    let (ctx, cancel) = Context::background().with_cancel();
    let (release, blocked) = mpsc::channel::<()>();
    cancel_later(cancel, ms(20));
    assert_eq!(
        run_within_5s(&ctx, move || blocked.recv().is_ok()),
        Err(Canceled)
    );
    let _ = release.send(());
}

#[test]
fn run_does_not_start_a_task_once_the_context_is_done() {
    let (ctx, cancel) = Context::background().with_cancel();
    cancel.cancel();
    let started = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&started);
    assert_eq!(
        run_within_5s(&ctx, move || {
            counter.fetch_add(1, Ordering::SeqCst);
        }),
        Err(Canceled)
    );
    thread::sleep(ms(20));
    assert_eq!(started.load(Ordering::SeqCst), 0, "the task was started");
}

#[test]
fn run_passes_on_a_panic_from_the_task() {
    let ctx = Context::background();
    let outcome = finishes_within_5s("Context::run with a panicking task", move || {
        panic::catch_unwind(AssertUnwindSafe(|| {
            ctx.run(|| -> u32 { panic!("the task failed") })
        }))
    });
    let payload = outcome.expect_err("run should panic when its task panics");
    assert_eq!(payload.downcast_ref::<&str>(), Some(&"the task failed"));
}

#[test]
fn process_items_handles_every_item() {
    let result = process_items(&Context::background(), &["item1", "item2", "item3"], ms(1));
    assert_eq!(
        result,
        Ok(vec![
            String::from("processed_item1"),
            String::from("processed_item2"),
            String::from("processed_item3"),
        ])
    );
}

#[test]
fn process_items_stops_between_items() {
    // 1,000 items of 5 ms each would take 5 seconds; the deadline is 100 ms.
    let (ctx, _cancel) = Context::background().with_timeout(ms(100));
    let result = finishes_within_5s("process_items", move || {
        let names: Vec<String> = (0..1_000).map(|i| format!("item{i}")).collect();
        let items: Vec<&str> = names.iter().map(String::as_str).collect();
        process_items(&ctx, &items, ms(5))
    });
    let Err(Interrupted { processed, reason }) = result else {
        panic!("process_items should have been interrupted, got {result:?}");
    };
    assert_eq!(reason, DeadlineExceeded);
    assert!(
        !processed.is_empty() && processed.len() < 20,
        "processed {} items; 5 ms each fits fewer than 20 into 100 ms",
        processed.len()
    );
    for (i, item) in processed.iter().enumerate() {
        assert_eq!(*item, format!("processed_item{i}"));
    }
}

#[test]
fn process_items_on_a_canceled_context() {
    let (ctx, cancel) = Context::background().with_cancel();
    cancel.cancel();
    assert_eq!(
        process_items(&ctx, &["a", "b"], ms(1)),
        Err(Interrupted {
            processed: Vec::new(),
            reason: Canceled
        })
    );
}

#[test]
fn contexts_and_handles_move_between_threads() {
    fn shareable<T: Send + Sync + Clone + 'static>() {}
    fn sendable<T: Send + 'static>() {}
    shareable::<Context>();
    sendable::<CancelHandle>();

    let (ctx, cancel) = Context::background().with_cancel();
    let worker = {
        let ctx = ctx.clone();
        thread::spawn(move || ctx.sleep(LONG))
    };
    thread::sleep(ms(20));
    cancel.cancel();
    let result = finishes_within_5s("a worker thread", move || worker.join());
    assert_eq!(result.expect("the worker panicked"), Err(Canceled));
}
