[View the Scoreboard](SCOREBOARD.md)

# Challenge 14: Microservices with gRPC-Style Services

## Problem Statement

Build a small microservice system: a user service and a product service, clients that call them across a thread boundary, interceptors that check and log calls, and an order service that combines the two.

The Go version uses real gRPC. In Rust that means `tonic` plus `protoc` to generate code from `.proto` files, which is a lot of machinery for one challenge (a tonic crate track is planned). This version keeps the ideas gRPC is built on and leaves out the wire format:

- **Service definitions** are traits: `UserService` and `ProductService`.
- **Status codes** are an enum mirroring gRPC's (`NotFound`, `PermissionDenied`, `Unavailable`, ...). The code is what callers branch on; the message is for people.
- **A remote call** goes through `Remote<S>` (already written for you): the service runs on its own thread, a request travels over a channel and the answer comes back over another one. If the service is gone, the call fails with `Unavailable`, as a network call would.
- **Interceptors** run on the server before every call and can reject it (authentication) or observe it (logging).
- **Composition:** `OrderService<U, P>` is generic over both services, so the same code works with in-memory services in a unit test and with remote clients in production.

## Types and Function Signatures

```rust
pub enum Code { InvalidArgument, NotFound, PermissionDenied, ResourceExhausted, Unauthenticated, Unavailable }
pub struct Status { pub code: Code, pub message: String }   // provided, with Display and Error

pub trait UserService {
    fn get_user(&self, id: u64) -> Result<User, Status>;
    fn validate_user(&self, id: u64) -> Result<bool, Status>;
}

pub trait ProductService {
    fn get_product(&self, id: u64) -> Result<Product, Status>;
    fn check_inventory(&self, id: u64, quantity: u32) -> Result<bool, Status>;
}

pub struct InMemoryUsers { pub users: HashMap<u64, User> }           // sample() is provided
pub struct InMemoryProducts { pub products: HashMap<u64, Product> }  // sample() is provided

pub struct CallInfo { pub method: &'static str, pub token: Option<String> }
pub trait Interceptor: Send + Sync { fn intercept(&self, call: &CallInfo) -> Result<(), Status>; }

pub struct Remote<S> { /* provided */ }
impl<S: Send + 'static> Remote<S> {
    pub fn spawn(service: S, interceptors: Vec<Box<dyn Interceptor>>) -> Self
    pub fn call<T: Send + 'static>(&self, info: CallInfo, handler: impl FnOnce(&S) -> Result<T, Status> + Send + 'static) -> Result<T, Status>
    pub fn shutdown(&self)
}

pub struct UserClient<S> { pub remote: Arc<Remote<S>>, pub token: Option<String> }       // impl UserService
pub struct ProductClient<S> { pub remote: Arc<Remote<S>>, pub token: Option<String> }    // impl ProductService

pub struct AuthInterceptor { pub token: String }                    // impl Interceptor
pub struct LoggingInterceptor { pub log: Arc<Mutex<Vec<String>>> }  // impl Interceptor

pub struct OrderService<U, P> { pub users: U, pub products: P, /* orders */ }
impl<U: UserService, P: ProductService> OrderService<U, P> {
    pub fn new(users: U, products: P) -> Self                      // provided
    pub fn create_order(&mut self, user_id: u64, product_id: u64, quantity: u32) -> Result<Order, Status>
    pub fn get_order(&self, id: u64) -> Result<Order, Status>
}
```

The sample data: users alice (1) and bob (2) are active, charlie (3) is not. Products: Laptop (1) $999.99 with 10 in stock, Phone (2) $499.99 with 20, Headphones (3) $99.99, sold out. Prices are in cents.

## Requirements

**In-memory services**

1. An id of `0` is `InvalidArgument`. An unknown id is `NotFound`.
2. `validate_user` returns whether the user is active (`NotFound` if they don't exist).
3. `check_inventory` returns whether at least `quantity` units are in stock. A quantity of `0` is `InvalidArgument`.

**Clients**

4. Each client method forwards the call through its `Remote` with the method name below and the client's token, and returns whatever the service returned. Status codes pass through unchanged.

| Method | Name |
|--------|------|
| `UserService::get_user` | `UserService/GetUser` |
| `UserService::validate_user` | `UserService/ValidateUser` |
| `ProductService::get_product` | `ProductService/GetProduct` |
| `ProductService::check_inventory` | `ProductService/CheckInventory` |

**Interceptors**

5. `AuthInterceptor` lets a call through only if its token is exactly the expected one, and otherwise returns `Unauthenticated`.
6. `LoggingInterceptor` appends the method name of each call that reaches it to the shared log, and lets it through.

**Orders**

7. `create_order` does its checks in this order, making only these calls:
   1. `quantity == 0`: `InvalidArgument`, without calling anything
   2. `users.validate_user(user_id)`: errors pass through; an inactive user is `PermissionDenied`
   3. `products.get_product(product_id)`: errors pass through
   4. `products.check_inventory(product_id, quantity)`: not enough stock is `ResourceExhausted`
8. A successful order gets the next id (1, 2, 3, ...; failed attempts don't use one) and `total_cents = price_cents * quantity`. Stock isn't reserved; that would need a saga or a distributed transaction, which is beyond this challenge.
9. `get_order` returns a stored order or `NotFound`.

## Example

```rust
let log = Arc::new(Mutex::new(Vec::new()));
let users = Arc::new(Remote::spawn(
    InMemoryUsers::sample(),
    vec![
        Box::new(AuthInterceptor { token: "s3cret".into() }),
        Box::new(LoggingInterceptor { log: log.clone() }),
    ],
));
let products = Arc::new(Remote::spawn(InMemoryProducts::sample(), vec![]));

let mut orders = OrderService::new(
    UserClient { remote: users.clone(), token: Some("s3cret".into()) },
    ProductClient { remote: products.clone(), token: None },
);

let order = orders.create_order(1, 2, 3)?;     // Order { id: 1, total_cents: 149_997, .. }
orders.create_order(3, 1, 1);                  // Err(PERMISSION_DENIED: user 3 is not active)
products.shutdown();
orders.create_order(1, 1, 1);                  // Err(UNAVAILABLE: ...)
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 14` from the repository root. It copies the starter code to `challenge-14/submissions/<your-username>/solution.rs`.
- **Implement** everything marked with `todo!()`. Leave `Remote` as it is.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-14/submissions/<your-username>
cargo test
```

Or from the `challenge-14/` directory:

```bash
./run_tests.sh <your-username>
```
