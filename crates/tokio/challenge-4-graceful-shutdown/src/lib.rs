use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

/// An accepted connection. In a real server it would hold a socket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    pub id: u32,
}

/// Serves one connection. The server runs many handlers at once.
pub trait Handler: Send + Sync + 'static {
    /// Serves `connection`. `shutdown` is cancelled when the server starts
    /// shutting down; a handler that can wrap up early watches it.
    fn handle(
        &self,
        connection: Connection,
        shutdown: CancellationToken,
    ) -> impl Future<Output = ()> + Send;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServerConfig {
    /// At most this many handlers run at once. While that many are running,
    /// new connections wait in the channel. At least 1.
    pub max_concurrent: usize,
    /// How long running handlers get to finish once shutdown starts.
    pub grace: Duration,
}

/// How the handlers of every accepted connection ended.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShutdownReport {
    /// Handlers that returned.
    pub completed: usize,
    /// Handlers that panicked.
    pub failed: usize,
    /// Handlers still running when the grace period ran out, which were
    /// aborted.
    pub aborted: usize,
}

/// Accepts connections from `connections` and serves each one with `handler`
/// in a task of its own, until `signal` completes or `connections` closes.
/// Then it shuts down: it stops accepting connections, cancels the token
/// every handler was given, and gives the handlers still running up to
/// `config.grace` to finish. Those still running after that are aborted.
/// Returns once every handler has finished or been aborted.
pub async fn serve<H: Handler>(
    _handler: Arc<H>,
    _connections: mpsc::Receiver<Connection>,
    _signal: impl Future<Output = ()>,
    config: ServerConfig,
) -> ShutdownReport {
    todo!(
        "serve up to {} connections at once, then shut down within {:?}",
        config.max_concurrent,
        config.grace
    )
}
