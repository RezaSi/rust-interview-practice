use std::sync::Barrier;
use std::thread;
use std::time::Duration;

use challenge_8::{ChatError, ChatServer, Client, Message};

const WAIT: Duration = Duration::from_secs(2);

/// Everything currently waiting in the client's inbox.
fn drain(client: &Client) -> Vec<Message> {
    std::iter::from_fn(|| client.try_receive()).collect()
}

fn broadcast(from: &str, text: &str) -> Message {
    Message::Broadcast {
        from: from.to_string(),
        text: text.to_string(),
    }
}

fn private(from: &str, text: &str) -> Message {
    Message::Private {
        from: from.to_string(),
        text: text.to_string(),
    }
}

#[test]
fn connect_returns_a_client() {
    let server = ChatServer::new();

    let alice = server.connect("alice").unwrap();

    assert_eq!(alice.username(), "alice");
    assert_eq!(server.online_users(), ["alice"]);
}

#[test]
fn empty_username_is_rejected() {
    let server = ChatServer::new();
    assert_eq!(server.connect("").err(), Some(ChatError::EmptyUsername));
    assert!(server.online_users().is_empty());
}

#[test]
fn taken_username_is_rejected() {
    let server = ChatServer::new();
    let _alice = server.connect("alice").unwrap();

    assert_eq!(
        server.connect("alice").err(),
        Some(ChatError::UsernameTaken("alice".to_string()))
    );
    assert!(
        server.connect("Alice").is_ok(),
        "usernames are case-sensitive"
    );
}

#[test]
fn online_users_are_sorted() {
    let server = ChatServer::new();
    let _clients: Vec<Client> = ["carol", "alice", "bob"]
        .iter()
        .map(|name| server.connect(name).unwrap())
        .collect();

    assert_eq!(server.online_users(), ["alice", "bob", "carol"]);
}

#[test]
fn connected_users_hear_about_new_ones() {
    let server = ChatServer::new();
    let alice = server.connect("alice").unwrap();
    let bob = server.connect("bob").unwrap();
    let carol = server.connect("carol").unwrap();

    assert_eq!(
        drain(&alice),
        [
            Message::Joined("bob".into()),
            Message::Joined("carol".into())
        ]
    );
    assert_eq!(drain(&bob), [Message::Joined("carol".into())]);
    assert_eq!(drain(&carol), [], "nobody joined after carol");
}

#[test]
fn broadcast_reaches_everyone_but_the_sender() {
    let server = ChatServer::new();
    let clients: Vec<Client> = ["alice", "bob", "carol"]
        .iter()
        .map(|name| server.connect(name).unwrap())
        .collect();
    for client in &clients {
        drain(client);
    }

    clients[0].broadcast("Hello everyone!");

    assert_eq!(drain(&clients[0]), []);
    for client in &clients[1..] {
        assert_eq!(drain(client), [broadcast("alice", "Hello everyone!")]);
    }
}

#[test]
fn private_message_reaches_only_the_recipient() {
    let server = ChatServer::new();
    let alice = server.connect("alice").unwrap();
    let bob = server.connect("bob").unwrap();
    let carol = server.connect("carol").unwrap();
    for client in [&alice, &bob, &carol] {
        drain(client);
    }

    alice.send_private("carol", "psst").unwrap();

    assert_eq!(carol.receive_timeout(WAIT), Some(private("alice", "psst")));
    assert_eq!(drain(&alice), []);
    assert_eq!(drain(&bob), []);
}

#[test]
fn private_message_to_an_unknown_user_fails() {
    let server = ChatServer::new();
    let alice = server.connect("alice").unwrap();
    let bob = server.connect("bob").unwrap();
    drain(&alice);

    assert_eq!(
        alice.send_private("zoe", "hello?"),
        Err(ChatError::RecipientNotFound("zoe".to_string()))
    );
    assert_eq!(drain(&bob), []);
}

#[test]
fn dropping_a_client_disconnects_it() {
    let server = ChatServer::new();
    let alice = server.connect("alice").unwrap();
    let bob = server.connect("bob").unwrap();
    drain(&alice);

    drop(bob);

    assert_eq!(server.online_users(), ["alice"]);
    assert_eq!(drain(&alice), [Message::Left("bob".into())]);
}

#[test]
fn a_disconnected_user_can_no_longer_be_reached() {
    let server = ChatServer::new();
    let alice = server.connect("alice").unwrap();
    drop(server.connect("bob").unwrap());

    assert_eq!(
        alice.send_private("bob", "are you there?"),
        Err(ChatError::RecipientNotFound("bob".to_string()))
    );
}

#[test]
fn username_is_free_again_after_disconnecting() {
    let server = ChatServer::new();
    drop(server.connect("alice").unwrap());

    let alice = server.connect("alice").unwrap();

    assert_eq!(alice.username(), "alice");
    assert_eq!(server.online_users(), ["alice"]);
}

#[test]
fn receive_timeout_returns_none_when_nothing_arrives() {
    let server = ChatServer::new();
    let alice = server.connect("alice").unwrap();

    assert_eq!(alice.receive_timeout(Duration::from_millis(20)), None);
    assert_eq!(alice.try_receive(), None);
}

#[test]
fn messages_arrive_in_the_order_they_were_sent() {
    let server = ChatServer::new();
    let alice = server.connect("alice").unwrap();
    let bob = server.connect("bob").unwrap();

    for i in 0..100 {
        alice.broadcast(&i.to_string());
    }
    alice.send_private("bob", "done").unwrap();

    let expected: Vec<Message> = (0..100)
        .map(|i| broadcast("alice", &i.to_string()))
        .chain([private("alice", "done")])
        .collect();
    assert_eq!(drain(&bob), expected);
}

#[test]
fn cloned_server_handles_share_the_same_chat() {
    let server = ChatServer::new();
    let handle = server.clone();

    let alice = handle.connect("alice").unwrap();
    let bob = server.connect("bob").unwrap();
    bob.send_private("alice", "hi").unwrap();

    assert_eq!(server.online_users(), ["alice", "bob"]);
    assert_eq!(
        drain(&alice),
        [Message::Joined("bob".into()), private("bob", "hi")]
    );
}

#[test]
fn a_client_can_wait_on_another_thread() {
    let server = ChatServer::new();
    let alice = server.connect("alice").unwrap();
    let bob = server.connect("bob").unwrap();

    let waiting = thread::spawn(move || bob.receive_timeout(WAIT));
    alice.send_private("bob", "ping").unwrap();

    assert_eq!(waiting.join().unwrap(), Some(private("alice", "ping")));
}

#[test]
fn handles_a_hundred_clients() {
    let server = ChatServer::new();
    let clients: Vec<Client> = (0..100)
        .map(|i| server.connect(&format!("user{i:03}")).unwrap())
        .collect();

    assert_eq!(server.online_users().len(), 100);
    assert_eq!(drain(&clients[0]).len(), 99, "user000 saw 99 others join");

    clients[99].broadcast("last one in");
    assert_eq!(drain(&clients[0]), [broadcast("user099", "last one in")]);
}

#[test]
fn concurrent_broadcasts_are_all_delivered_in_order() {
    let server = ChatServer::new();
    let names: Vec<String> = (0..10).map(|i| format!("user{i}")).collect();
    let clients: Vec<Client> = names.iter().map(|n| server.connect(n).unwrap()).collect();
    for client in &clients {
        drain(client);
    }
    let start = Barrier::new(clients.len());

    // Each thread takes ownership of one client, broadcasts from it and hands it back.
    let clients: Vec<Client> = thread::scope(|scope| {
        let handles: Vec<_> = clients
            .into_iter()
            .map(|client| {
                let start = &start;
                scope.spawn(move || {
                    start.wait();
                    for i in 0..20 {
                        client.broadcast(&i.to_string());
                    }
                    client
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });

    let in_order: Vec<String> = (0..20).map(|i| i.to_string()).collect();
    for client in &clients {
        let received = drain(client);
        assert_eq!(
            received.len(),
            9 * 20,
            "{} missed messages",
            client.username()
        );
        for sender in names.iter().filter(|n| n.as_str() != client.username()) {
            let texts: Vec<String> = received
                .iter()
                .filter_map(|m| match m {
                    Message::Broadcast { from, text } if from == sender => Some(text.clone()),
                    _ => None,
                })
                .collect();
            assert_eq!(
                texts,
                in_order,
                "{sender}'s messages to {}",
                client.username()
            );
        }
    }
}

#[test]
fn errors_have_readable_messages() {
    assert_eq!(
        ChatError::EmptyUsername.to_string(),
        "username must not be empty"
    );
    assert_eq!(
        ChatError::UsernameTaken("alice".into()).to_string(),
        "username alice is already taken"
    );
    assert_eq!(
        ChatError::RecipientNotFound("zoe".into()).to_string(),
        "no user called zoe is connected"
    );
}
