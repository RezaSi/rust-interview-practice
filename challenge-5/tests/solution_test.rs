use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use challenge_5::{Handler, Request, Response, auth_middleware, logging_middleware, setup_server};

fn get(path: &str) -> Request {
    Request::new("GET", path)
}

fn with_token(request: Request, token: &str) -> Request {
    request.with_header("X-Auth-Token", token)
}

fn answer(body: &'static str) -> Handler {
    Box::new(move |_request: &Request| Response::ok(body))
}

#[test]
fn header_names_are_case_insensitive() {
    let request = get("/")
        .with_header("Content-Type", "text/plain")
        .with_header("x-auth-token", "secret");

    assert_eq!(request.header("X-Auth-Token"), Some("secret"));
    assert_eq!(request.header("CONTENT-TYPE"), Some("text/plain"));
}

#[test]
fn missing_header_is_none() {
    let request = get("/").with_header("Accept", "*/*");
    assert_eq!(request.header("X-Auth-Token"), None);
}

#[test]
fn first_header_wins_when_repeated() {
    let request = get("/")
        .with_header("X-Auth-Token", "first")
        .with_header("x-auth-token", "second");
    assert_eq!(request.header("X-Auth-Token"), Some("first"));
}

#[test]
fn hello_is_public() {
    let server = setup_server();

    for request in [
        get("/hello"),
        with_token(get("/hello"), "wrong"),
        with_token(get("/hello"), "secret"),
    ] {
        assert_eq!(
            server.handle(&request),
            Response::ok("Hello!"),
            "{request:?}"
        );
    }
}

#[test]
fn secure_without_token_is_unauthorized() {
    let response = setup_server().handle(&get("/secure"));
    assert_eq!(response, Response::unauthorized());
}

#[test]
fn secure_with_wrong_token_is_unauthorized() {
    let server = setup_server();

    for token in [
        "invalid",
        "",
        "Secret",
        "secret ",
        " secret",
        "secretsecret",
    ] {
        let response = server.handle(&with_token(get("/secure"), token));
        assert_eq!(response, Response::unauthorized(), "token {token:?}");
    }
}

#[test]
fn secure_with_correct_token() {
    let server = setup_server();

    let response = server.handle(&with_token(get("/secure"), "secret"));
    assert_eq!(response, Response::ok("You are authorized!"));

    let lowercase_name = get("/secure").with_header("x-auth-token", "secret");
    assert_eq!(server.handle(&lowercase_name).status, 200);
}

#[test]
fn method_does_not_matter() {
    let server = setup_server();

    let allowed = with_token(Request::new("POST", "/secure"), "secret");
    assert_eq!(server.handle(&allowed), Response::ok("You are authorized!"));

    let rejected = Request::new("POST", "/secure");
    assert_eq!(server.handle(&rejected), Response::unauthorized());
}

#[test]
fn unknown_path_is_not_found() {
    let server = setup_server();

    assert_eq!(server.handle(&get("/admin")), Response::not_found());
    assert_eq!(
        server.handle(&with_token(get("/secure/"), "secret")),
        Response::not_found()
    );
}

#[test]
fn rejected_requests_never_reach_the_handler() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&calls);
    let handler = auth_middleware(Box::new(move |_request: &Request| {
        counter.fetch_add(1, Ordering::SeqCst);
        Response::ok("done")
    }));

    handler(&get("/anything"));
    handler(&with_token(get("/anything"), "nope"));
    assert_eq!(
        calls.load(Ordering::SeqCst),
        0,
        "the handler ran without a valid token"
    );

    assert_eq!(
        handler(&with_token(get("/anything"), "secret")),
        Response::ok("done")
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[test]
fn middleware_passes_the_request_through() {
    let handler = auth_middleware(Box::new(|request: &Request| {
        Response::ok(&format!("{} {}", request.method, request.path))
    }));

    let response = handler(&with_token(Request::new("DELETE", "/items/7"), "secret"));

    assert_eq!(response, Response::ok("DELETE /items/7"));
}

#[test]
fn logging_records_every_request() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let handler = logging_middleware(auth_middleware(answer("ok")), Arc::clone(&log));

    handler(&get("/secure"));
    handler(&with_token(Request::new("PUT", "/secure"), "secret"));

    assert_eq!(*log.lock().unwrap(), ["GET /secure 401", "PUT /secure 200"]);
}

#[test]
fn middleware_order_matters() {
    let log = Arc::new(Mutex::new(Vec::new()));
    // Authentication runs first, so rejected requests never reach the logger.
    let handler = auth_middleware(logging_middleware(answer("ok"), Arc::clone(&log)));

    handler(&get("/secure"));
    handler(&with_token(get("/secure"), "secret"));

    assert_eq!(*log.lock().unwrap(), ["GET /secure 200"]);
}

#[test]
fn server_can_be_shared_between_threads() {
    let server = setup_server();

    thread::scope(|scope| {
        for i in 0..8 {
            let server = &server;
            scope.spawn(move || {
                let token = if i % 2 == 0 { "secret" } else { "wrong" };
                let response = server.handle(&with_token(get("/secure"), token));
                assert_eq!(response.status, if i % 2 == 0 { 200 } else { 401 });
            });
        }
    });
}
