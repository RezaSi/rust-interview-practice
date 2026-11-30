use std::sync::{Arc, Mutex};

use challenge_14::{
    AuthInterceptor, CallInfo, Code, InMemoryProducts, InMemoryUsers, Interceptor,
    LoggingInterceptor, Order, OrderService, ProductClient, ProductService, Remote, Status,
    UserClient, UserService,
};

fn code<T: std::fmt::Debug>(result: Result<T, Status>) -> Code {
    result.expect_err("expected an error").code
}

fn local_orders() -> OrderService<InMemoryUsers, InMemoryProducts> {
    OrderService::new(InMemoryUsers::sample(), InMemoryProducts::sample())
}

fn user_client(
    remote: &Arc<Remote<InMemoryUsers>>,
    token: Option<&str>,
) -> UserClient<InMemoryUsers> {
    UserClient {
        remote: Arc::clone(remote),
        token: token.map(str::to_string),
    }
}

fn product_client(
    remote: &Arc<Remote<InMemoryProducts>>,
    token: Option<&str>,
) -> ProductClient<InMemoryProducts> {
    ProductClient {
        remote: Arc::clone(remote),
        token: token.map(str::to_string),
    }
}

#[test]
fn get_user() {
    let users = InMemoryUsers::sample();

    let alice = users.get_user(1).unwrap();

    assert_eq!(
        (alice.id, alice.username.as_str(), alice.active),
        (1, "alice", true)
    );
    assert_eq!(code(users.get_user(99)), Code::NotFound);
}

#[test]
fn id_zero_is_an_invalid_argument() {
    assert_eq!(
        code(InMemoryUsers::sample().get_user(0)),
        Code::InvalidArgument
    );
    assert_eq!(
        code(InMemoryUsers::sample().validate_user(0)),
        Code::InvalidArgument
    );
    assert_eq!(
        code(InMemoryProducts::sample().get_product(0)),
        Code::InvalidArgument
    );
}

#[test]
fn validate_user_reports_whether_the_user_is_active() {
    let users = InMemoryUsers::sample();

    assert_eq!(users.validate_user(1), Ok(true));
    assert_eq!(users.validate_user(3), Ok(false));
    assert_eq!(code(users.validate_user(42)), Code::NotFound);
}

#[test]
fn get_product() {
    let products = InMemoryProducts::sample();

    let phone = products.get_product(2).unwrap();

    assert_eq!(
        (phone.name.as_str(), phone.price_cents, phone.inventory),
        ("Phone", 49_999, 20)
    );
    assert_eq!(code(products.get_product(7)), Code::NotFound);
}

#[test]
fn check_inventory() {
    let products = InMemoryProducts::sample();

    assert_eq!(products.check_inventory(1, 10), Ok(true));
    assert_eq!(products.check_inventory(1, 11), Ok(false));
    assert_eq!(products.check_inventory(3, 1), Ok(false));
    assert_eq!(code(products.check_inventory(9, 1)), Code::NotFound);
    assert_eq!(code(products.check_inventory(1, 0)), Code::InvalidArgument);
}

#[test]
fn create_order() {
    let mut orders = local_orders();

    let first = orders.create_order(1, 1, 2).unwrap();
    let second = orders.create_order(2, 2, 1).unwrap();

    assert_eq!(
        first,
        Order {
            id: 1,
            user_id: 1,
            product_id: 1,
            quantity: 2,
            total_cents: 199_998,
        }
    );
    assert_eq!((second.id, second.total_cents), (2, 49_999));
}

#[test]
fn create_order_failures_use_the_right_codes() {
    let mut orders = local_orders();

    assert_eq!(code(orders.create_order(1, 1, 0)), Code::InvalidArgument);
    assert_eq!(code(orders.create_order(99, 1, 1)), Code::NotFound);
    assert_eq!(
        code(orders.create_order(3, 1, 1)),
        Code::PermissionDenied,
        "charlie is inactive"
    );
    assert_eq!(code(orders.create_order(1, 99, 1)), Code::NotFound);
    assert_eq!(
        code(orders.create_order(1, 3, 1)),
        Code::ResourceExhausted,
        "headphones are sold out"
    );
    assert_eq!(code(orders.create_order(1, 1, 11)), Code::ResourceExhausted);
}

#[test]
fn failed_orders_are_not_recorded() {
    let mut orders = local_orders();
    orders.create_order(3, 1, 1).unwrap_err();

    let order = orders.create_order(1, 2, 3).unwrap();

    assert_eq!(order.id, 1, "ids are only used by successful orders");
    assert_eq!(code(orders.get_order(2)), Code::NotFound);
}

#[test]
fn get_order() {
    let mut orders = local_orders();
    let created = orders.create_order(2, 1, 1).unwrap();

    assert_eq!(orders.get_order(created.id), Ok(created));
    assert_eq!(code(orders.get_order(42)), Code::NotFound);
}

#[test]
fn clients_call_services_on_another_thread() {
    let users = Arc::new(Remote::spawn(InMemoryUsers::sample(), vec![]));
    let products = Arc::new(Remote::spawn(InMemoryProducts::sample(), vec![]));
    let mut orders = OrderService::new(user_client(&users, None), product_client(&products, None));

    let order = orders.create_order(2, 1, 3).unwrap();

    assert_eq!(order.total_cents, 299_997);
    assert_eq!(code(orders.create_order(3, 1, 1)), Code::PermissionDenied);
}

#[test]
fn status_codes_survive_the_trip() {
    let products = Arc::new(Remote::spawn(InMemoryProducts::sample(), vec![]));
    let client = product_client(&products, None);

    assert_eq!(client.get_product(1).unwrap().name, "Laptop");
    assert_eq!(code(client.get_product(5)), Code::NotFound);
    assert_eq!(code(client.check_inventory(2, 0)), Code::InvalidArgument);
}

#[test]
fn a_stopped_service_is_unavailable() {
    let users = Arc::new(Remote::spawn(InMemoryUsers::sample(), vec![]));
    let client = user_client(&users, None);
    assert!(client.get_user(1).is_ok());

    users.shutdown();

    assert_eq!(code(client.get_user(1)), Code::Unavailable);
}

#[test]
fn orders_fail_when_a_dependency_is_down() {
    let users = Arc::new(Remote::spawn(InMemoryUsers::sample(), vec![]));
    let products = Arc::new(Remote::spawn(InMemoryProducts::sample(), vec![]));
    let mut orders = OrderService::new(user_client(&users, None), product_client(&products, None));

    products.shutdown();

    assert_eq!(code(orders.create_order(1, 1, 1)), Code::Unavailable);
}

#[test]
fn auth_interceptor_checks_the_token() {
    let interceptor = AuthInterceptor {
        token: "s3cret".to_string(),
    };
    let call = |token: Option<&str>| CallInfo {
        method: "UserService/GetUser",
        token: token.map(str::to_string),
    };

    assert_eq!(interceptor.intercept(&call(Some("s3cret"))), Ok(()));
    assert_eq!(
        code(interceptor.intercept(&call(None))),
        Code::Unauthenticated
    );
    assert_eq!(
        code(interceptor.intercept(&call(Some("S3CRET")))),
        Code::Unauthenticated
    );
}

#[test]
fn rejected_calls_never_reach_the_service() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let users = Arc::new(Remote::spawn(
        InMemoryUsers::sample(),
        vec![
            Box::new(AuthInterceptor {
                token: "s3cret".to_string(),
            }),
            Box::new(LoggingInterceptor {
                log: Arc::clone(&log),
            }),
        ],
    ));

    assert_eq!(
        code(user_client(&users, None).get_user(1)),
        Code::Unauthenticated
    );
    assert_eq!(
        code(user_client(&users, Some("guess")).validate_user(1)),
        Code::Unauthenticated
    );
    assert!(user_client(&users, Some("s3cret")).get_user(1).is_ok());

    assert_eq!(
        *log.lock().unwrap(),
        ["UserService/GetUser"],
        "only the authenticated call gets past the auth interceptor"
    );
}

#[test]
fn logging_interceptor_records_every_call_in_order() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let users = Arc::new(Remote::spawn(
        InMemoryUsers::sample(),
        vec![Box::new(LoggingInterceptor {
            log: Arc::clone(&log),
        })],
    ));
    let products = Arc::new(Remote::spawn(
        InMemoryProducts::sample(),
        vec![Box::new(LoggingInterceptor {
            log: Arc::clone(&log),
        })],
    ));
    let mut orders = OrderService::new(user_client(&users, None), product_client(&products, None));

    orders.create_order(1, 2, 1).unwrap();

    assert_eq!(
        *log.lock().unwrap(),
        [
            "UserService/ValidateUser",
            "ProductService/GetProduct",
            "ProductService/CheckInventory",
        ]
    );
}
