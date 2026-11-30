use std::collections::HashMap;
use std::fmt;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

// ---------------------------------------------------------------------------
// Status codes (provided)
// ---------------------------------------------------------------------------

/// The subset of gRPC status codes these services use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Code {
    InvalidArgument,
    NotFound,
    PermissionDenied,
    ResourceExhausted,
    Unauthenticated,
    Unavailable,
}

impl Code {
    /// The name gRPC uses for this code, like `NOT_FOUND`.
    pub fn as_str(self) -> &'static str {
        match self {
            Code::InvalidArgument => "INVALID_ARGUMENT",
            Code::NotFound => "NOT_FOUND",
            Code::PermissionDenied => "PERMISSION_DENIED",
            Code::ResourceExhausted => "RESOURCE_EXHAUSTED",
            Code::Unauthenticated => "UNAUTHENTICATED",
            Code::Unavailable => "UNAVAILABLE",
        }
    }
}

/// The error every service call can return: a code plus a human-readable message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    pub code: Code,
    pub message: String,
}

impl Status {
    pub fn new(code: Code, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code.as_str(), self.message)
    }
}

impl std::error::Error for Status {}

// ---------------------------------------------------------------------------
// Data (provided)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: u64,
    pub username: String,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub price_cents: u64,
    pub inventory: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub id: u64,
    pub user_id: u64,
    pub product_id: u64,
    pub quantity: u32,
    pub total_cents: u64,
}

// ---------------------------------------------------------------------------
// Service definitions (provided)
// ---------------------------------------------------------------------------

pub trait UserService {
    fn get_user(&self, id: u64) -> Result<User, Status>;
    /// Whether the user exists and is active.
    fn validate_user(&self, id: u64) -> Result<bool, Status>;
}

pub trait ProductService {
    fn get_product(&self, id: u64) -> Result<Product, Status>;
    /// Whether at least `quantity` units are in stock.
    fn check_inventory(&self, id: u64, quantity: u32) -> Result<bool, Status>;
}

// ---------------------------------------------------------------------------
// In-memory services
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct InMemoryUsers {
    pub users: HashMap<u64, User>,
}

impl InMemoryUsers {
    /// alice (1) and bob (2) are active, charlie (3) is not.
    pub fn sample() -> Self {
        let users = [(1, "alice", true), (2, "bob", true), (3, "charlie", false)]
            .into_iter()
            .map(|(id, name, active)| {
                let user = User {
                    id,
                    username: name.to_string(),
                    active,
                };
                (id, user)
            })
            .collect();
        Self { users }
    }
}

impl UserService for InMemoryUsers {
    fn get_user(&self, id: u64) -> Result<User, Status> {
        todo!("look up user {id} among {}", self.users.len())
    }

    fn validate_user(&self, id: u64) -> Result<bool, Status> {
        todo!("validate user {id}")
    }
}

#[derive(Debug, Clone, Default)]
pub struct InMemoryProducts {
    pub products: HashMap<u64, Product>,
}

impl InMemoryProducts {
    /// Laptop (1): $999.99, 10 in stock. Phone (2): $499.99, 20 in stock.
    /// Headphones (3): $99.99, out of stock.
    pub fn sample() -> Self {
        let products = [
            (1, "Laptop", 99_999, 10),
            (2, "Phone", 49_999, 20),
            (3, "Headphones", 9_999, 0),
        ]
        .into_iter()
        .map(|(id, name, price_cents, inventory)| {
            let product = Product {
                id,
                name: name.to_string(),
                price_cents,
                inventory,
            };
            (id, product)
        })
        .collect();
        Self { products }
    }
}

impl ProductService for InMemoryProducts {
    fn get_product(&self, id: u64) -> Result<Product, Status> {
        todo!("look up product {id} among {}", self.products.len())
    }

    fn check_inventory(&self, id: u64, quantity: u32) -> Result<bool, Status> {
        todo!("check whether {quantity} of product {id} are in stock")
    }
}

// ---------------------------------------------------------------------------
// Transport (provided): a service running on its own thread
// ---------------------------------------------------------------------------

/// What the server knows about an incoming call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallInfo {
    /// The full method name, like "UserService/GetUser".
    pub method: &'static str,
    /// The token the client sent, like gRPC's `authorization` metadata.
    pub token: Option<String>,
}

/// Runs on the server before every call. Returning an error rejects the call.
pub trait Interceptor: Send + Sync {
    fn intercept(&self, call: &CallInfo) -> Result<(), Status>;
}

type Job<S> = Box<dyn FnOnce(&S, &[Box<dyn Interceptor>]) + Send>;

/// A service running on its own thread. Calls travel to it over a channel
/// and the answer comes back over another one, like a request over a network.
pub struct Remote<S> {
    jobs: Mutex<Option<Sender<Job<S>>>>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

impl<S: Send + 'static> Remote<S> {
    /// Starts `service` on its own thread. Every call passes through the
    /// interceptors, in order, before it reaches the service.
    pub fn spawn(service: S, interceptors: Vec<Box<dyn Interceptor>>) -> Self {
        let (jobs, incoming) = mpsc::channel::<Job<S>>();
        let worker = thread::spawn(move || {
            for job in incoming {
                job(&service, &interceptors);
            }
        });
        Self {
            jobs: Mutex::new(Some(jobs)),
            worker: Mutex::new(Some(worker)),
        }
    }

    /// Sends a call to the service and waits for the answer. Fails with
    /// `Code::Unavailable` when the service has been shut down or never answers.
    pub fn call<T: Send + 'static>(
        &self,
        info: CallInfo,
        handler: impl FnOnce(&S) -> Result<T, Status> + Send + 'static,
    ) -> Result<T, Status> {
        let method = info.method;
        let (reply, answer) = mpsc::channel();
        let job: Job<S> = Box::new(move |service, interceptors| {
            let result = interceptors
                .iter()
                .try_for_each(|interceptor| interceptor.intercept(&info))
                .and_then(|()| handler(service));
            let _ = reply.send(result);
        });

        let sent = match self.jobs.lock().unwrap().as_ref() {
            Some(jobs) => jobs.send(job).is_ok(),
            None => false,
        };
        if !sent {
            return Err(Status::new(
                Code::Unavailable,
                format!("{method}: service is down"),
            ));
        }
        answer
            .recv_timeout(Duration::from_secs(5))
            .unwrap_or_else(|_| {
                Err(Status::new(
                    Code::Unavailable,
                    format!("{method}: no answer"),
                ))
            })
    }
}

impl<S> Remote<S> {
    /// Stops the service thread. Later calls fail with `Code::Unavailable`.
    pub fn shutdown(&self) {
        self.jobs.lock().unwrap().take();
        if let Some(worker) = self.worker.lock().unwrap().take() {
            let _ = worker.join();
        }
    }
}

impl<S> Drop for Remote<S> {
    fn drop(&mut self) {
        self.shutdown();
    }
}

// ---------------------------------------------------------------------------
// Clients
// ---------------------------------------------------------------------------

/// Calls a `UserService` running in a `Remote`.
pub struct UserClient<S> {
    pub remote: Arc<Remote<S>>,
    pub token: Option<String>,
}

impl<S: UserService + Send + 'static> UserService for UserClient<S> {
    fn get_user(&self, id: u64) -> Result<User, Status> {
        todo!(
            "call UserService/GetUser for {id} with token {:?}",
            self.token
        )
    }

    fn validate_user(&self, id: u64) -> Result<bool, Status> {
        todo!("call UserService/ValidateUser for {id}")
    }
}

/// Calls a `ProductService` running in a `Remote`.
pub struct ProductClient<S> {
    pub remote: Arc<Remote<S>>,
    pub token: Option<String>,
}

impl<S: ProductService + Send + 'static> ProductService for ProductClient<S> {
    fn get_product(&self, id: u64) -> Result<Product, Status> {
        todo!(
            "call ProductService/GetProduct for {id} with token {:?}",
            self.token
        )
    }

    fn check_inventory(&self, id: u64, quantity: u32) -> Result<bool, Status> {
        todo!("call ProductService/CheckInventory for {quantity} of {id}")
    }
}

// ---------------------------------------------------------------------------
// Interceptors
// ---------------------------------------------------------------------------

/// Rejects every call that doesn't carry exactly this token.
pub struct AuthInterceptor {
    pub token: String,
}

impl Interceptor for AuthInterceptor {
    fn intercept(&self, call: &CallInfo) -> Result<(), Status> {
        todo!("compare {:?} with the expected token", call.token)
    }
}

/// Records the method name of every call that reaches it.
pub struct LoggingInterceptor {
    pub log: Arc<Mutex<Vec<String>>>,
}

impl Interceptor for LoggingInterceptor {
    fn intercept(&self, call: &CallInfo) -> Result<(), Status> {
        todo!("record {} in {:?}", call.method, self.log)
    }
}

// ---------------------------------------------------------------------------
// Orders
// ---------------------------------------------------------------------------

/// Creates orders by asking the user and product services.
pub struct OrderService<U, P> {
    pub users: U,
    pub products: P,
    orders: Vec<Order>,
}

impl<U: UserService, P: ProductService> OrderService<U, P> {
    pub fn new(users: U, products: P) -> Self {
        Self {
            users,
            products,
            orders: Vec::new(),
        }
    }

    /// Checks the user and the product, then records an order.
    pub fn create_order(
        &mut self,
        user_id: u64,
        product_id: u64,
        quantity: u32,
    ) -> Result<Order, Status> {
        todo!(
            "order {quantity} of product {product_id} for user {user_id} ({} orders so far)",
            self.orders.len()
        )
    }

    /// The order with this id.
    pub fn get_order(&self, id: u64) -> Result<Order, Status> {
        todo!("find order {id}")
    }
}
