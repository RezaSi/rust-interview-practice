use std::any::Any;
use std::error::Error;
use std::fmt;
use std::time::{Duration, Instant};

// ---------------------------------------------------------------------------
// Provided: errors
// ---------------------------------------------------------------------------

/// Why a context is done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextError {
    /// `cancel` was called on the context or one of its ancestors.
    Canceled,
    /// The context's deadline passed.
    DeadlineExceeded,
}

impl fmt::Display for ContextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ContextError::Canceled => write!(f, "context canceled"),
            ContextError::DeadlineExceeded => write!(f, "context deadline exceeded"),
        }
    }
}

impl Error for ContextError {}

/// `process_items` stopped before the end: what it finished, and why it
/// stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interrupted {
    pub processed: Vec<String>,
    pub reason: ContextError,
}

impl fmt::Display for Interrupted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "stopped after {} items: {}",
            self.processed.len(),
            self.reason
        )
    }
}

impl Error for Interrupted {}

// ---------------------------------------------------------------------------
// The context
// ---------------------------------------------------------------------------

/// Carries cancellation, a deadline and values through a call tree. Clones
/// share everything: cancelling one cancels them all.
#[derive(Clone)]
pub struct Context {
    // Replace `_todo` with the fields your design needs.
    _todo: (),
}

/// Cancels the context it was created with, and everything derived from it.
/// Dropping a handle doesn't cancel anything.
pub struct CancelHandle {
    // Replace `_todo` with the fields your design needs.
    _todo: (),
}

impl CancelHandle {
    pub fn cancel(&self) {
        todo!("cancel the context")
    }
}

impl Context {
    /// The root of every tree of contexts: never canceled, no deadline, no
    /// values.
    pub fn background() -> Context {
        todo!("create the background context")
    }

    /// A child that's done when the handle cancels it, or when this context
    /// is done.
    pub fn with_cancel(&self) -> (Context, CancelHandle) {
        todo!("create a cancellable child")
    }

    /// Like `with_cancel`, plus a deadline `timeout` from now. A child can't
    /// outlive its parent: if this context's deadline is sooner, that one
    /// counts.
    pub fn with_timeout(&self, timeout: Duration) -> (Context, CancelHandle) {
        todo!("create a child that times out after {timeout:?}")
    }

    /// A child carrying `value`. Values are looked up by their type.
    pub fn with_value<T: Any + Send + Sync>(&self, _value: T) -> Context {
        todo!("create a child that carries a value")
    }

    /// The nearest value of type `T`: in this context, or else in its closest
    /// ancestor that has one.
    pub fn value<T: Any>(&self) -> Option<&T> {
        todo!("look up a value by its type")
    }

    /// The earliest deadline of this context and its ancestors.
    pub fn deadline(&self) -> Option<Instant> {
        todo!("return the deadline")
    }

    /// Why the context is done, or `None` while it isn't. Once it's done, the
    /// answer never changes.
    pub fn err(&self) -> Option<ContextError> {
        todo!("check whether the context is done")
    }

    pub fn is_done(&self) -> bool {
        self.err().is_some()
    }

    /// Sleeps for `duration`, unless the context is done first. `Ok(())`
    /// means the whole time passed; otherwise it returns as soon as the
    /// context is done, with the reason.
    pub fn sleep(&self, duration: Duration) -> Result<(), ContextError> {
        todo!("sleep for {duration:?} unless the context is done first")
    }

    /// Runs `task` on another thread and returns its result, unless the
    /// context is done first. The task keeps running in that case: nothing
    /// can stop a thread from the outside. If the context is already done,
    /// the task doesn't start. If the task panics, `run` panics too.
    pub fn run<T: Send + 'static>(
        &self,
        _task: impl FnOnce() -> T + Send + 'static,
    ) -> Result<T, ContextError> {
        todo!("run a task unless the context is done first")
    }
}

/// Processes the items in order, taking `per_item` for each, and turns each
/// one into `"processed_<item>"`. Checks the context between items and stops
/// as soon as it's done; an item that was interrupted isn't counted.
pub fn process_items(
    _ctx: &Context,
    items: &[&str],
    per_item: Duration,
) -> Result<Vec<String>, Interrupted> {
    todo!("process {} items taking {per_item:?} each", items.len())
}
