use serde_challenge_2::{
    ClientMessage, Currency, Event, Recipients, Storage, message_to_json, parse_event,
    parse_message, parse_recipients, parse_storage, storage_to_json,
};
use serde_json::{Value, json};

fn as_value(json: &str) -> Value {
    serde_json::from_str(json).unwrap_or_else(|error| panic!("invalid JSON ({error}): {json}"))
}

fn channels(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

// ---------------------------------------------------------------------------
// Webhook events: internally tagged
// ---------------------------------------------------------------------------

#[test]
fn parse_event_reads_each_event_type() {
    let cases = [
        (
            r#"{"type": "payment.succeeded", "paymentId": "pay_1", "amountCents": 1999, "currency": "EUR"}"#,
            Event::PaymentSucceeded {
                payment_id: String::from("pay_1"),
                amount_cents: 1999,
                currency: Currency::Eur,
            },
        ),
        (
            r#"{"type": "payment.failed", "paymentId": "pay_2", "reason": "card_declined"}"#,
            Event::PaymentFailed {
                payment_id: String::from("pay_2"),
                reason: String::from("card_declined"),
            },
        ),
        (
            r#"{"type": "refund.issued", "refundId": "re_1", "paymentId": "pay_1", "amountCents": 500}"#,
            Event::RefundIssued {
                refund_id: String::from("re_1"),
                payment_id: String::from("pay_1"),
                amount_cents: 500,
            },
        ),
    ];
    for (json, expected) in cases {
        assert_eq!(parse_event(json).expect(json), expected);
    }
}

#[test]
fn parse_event_finds_the_type_anywhere_in_the_object() {
    let json = r#"{"paymentId": "pay_2", "reason": "expired_card", "type": "payment.failed"}"#;
    assert_eq!(
        parse_event(json).expect("the type comes last"),
        Event::PaymentFailed {
            payment_id: String::from("pay_2"),
            reason: String::from("expired_card"),
        }
    );
}

#[test]
fn parse_event_turns_event_types_it_does_not_know_into_unknown() {
    let json = r#"{"type": "dispute.created", "disputeId": "dp_1", "amountCents": 1999}"#;
    assert_eq!(
        parse_event(json).expect("a newer event type"),
        Event::Unknown
    );
}

#[test]
fn parse_event_needs_the_type_and_the_fields_of_its_event() {
    let error =
        parse_event(r#"{"paymentId": "pay_2", "reason": "card_declined"}"#).expect_err("no type");
    assert!(
        error.to_string().contains("missing field `type`"),
        "{error}"
    );

    let error =
        parse_event(r#"{"type": "payment.failed", "paymentId": "pay_2"}"#).expect_err("no reason");
    assert!(
        error.to_string().contains("missing field `reason`"),
        "{error}"
    );
}

#[test]
fn parse_event_reads_currency_codes_in_capitals() {
    for (code, currency) in [
        ("USD", Currency::Usd),
        ("EUR", Currency::Eur),
        ("GBP", Currency::Gbp),
    ] {
        let json = format!(
            r#"{{"type": "payment.succeeded", "paymentId": "p", "amountCents": 1, "currency": "{code}"}}"#
        );
        assert!(
            matches!(parse_event(&json), Ok(Event::PaymentSucceeded { currency: c, .. }) if c == currency),
            "{json}"
        );
    }
    let json =
        r#"{"type": "payment.succeeded", "paymentId": "p", "amountCents": 1, "currency": "usd"}"#;
    assert!(parse_event(json).is_err(), "currency codes are capitals");
}

// ---------------------------------------------------------------------------
// Client messages: adjacently tagged
// ---------------------------------------------------------------------------

#[test]
fn message_to_json_puts_the_op_next_to_its_data() {
    let subscribe = ClientMessage::Subscribe {
        channels: channels(&["general", "random"]),
    };
    assert_eq!(
        as_value(&message_to_json(&subscribe)),
        json!({"op": "subscribe", "data": {"channels": ["general", "random"]}})
    );
    let publish = ClientMessage::Publish(String::from("hello"));
    assert_eq!(
        as_value(&message_to_json(&publish)),
        json!({"op": "publish", "data": "hello"})
    );
}

#[test]
fn message_to_json_writes_ping_without_data() {
    assert_eq!(
        as_value(&message_to_json(&ClientMessage::Ping)),
        json!({"op": "ping"})
    );
}

#[test]
fn parse_message_reads_the_op_and_data_in_either_order() {
    let json = r#"{"data": {"channels": ["random"]}, "op": "unsubscribe"}"#;
    assert_eq!(
        parse_message(json).expect("data first"),
        ClientMessage::Unsubscribe {
            channels: channels(&["random"])
        }
    );
}

#[test]
fn messages_survive_a_round_trip() {
    let messages = [
        ClientMessage::Subscribe {
            channels: channels(&["general"]),
        },
        ClientMessage::Unsubscribe {
            channels: Vec::new(),
        },
        ClientMessage::Publish(String::from("{\"not\": \"json\"}")),
        ClientMessage::Ping,
    ];
    for message in messages {
        let json = message_to_json(&message);
        assert_eq!(parse_message(&json).expect(&json), message);
    }
}

#[test]
fn parse_message_rejects_an_unknown_op() {
    let error = parse_message(r#"{"op": "shutdown"}"#).expect_err("not an op");
    assert!(
        error.to_string().contains("unknown variant `shutdown`"),
        "{error}"
    );
}

// ---------------------------------------------------------------------------
// Storage settings: externally tagged
// ---------------------------------------------------------------------------

#[test]
fn storage_to_json_names_the_backend_around_its_settings() {
    let cases = [
        (Storage::Memory, json!("memory")),
        (
            Storage::Disk {
                path: String::from("/var/lib/app"),
            },
            json!({"disk": {"path": "/var/lib/app"}}),
        ),
        (
            Storage::S3 {
                bucket: String::from("uploads"),
                region: String::from("eu-west-1"),
            },
            json!({"s3": {"bucket": "uploads", "region": "eu-west-1"}}),
        ),
    ];
    for (storage, expected) in cases {
        assert_eq!(as_value(&storage_to_json(&storage)), expected);
    }
}

#[test]
fn parse_storage_reads_each_backend() {
    assert_eq!(
        parse_storage(r#""memory""#).expect("memory"),
        Storage::Memory
    );
    assert_eq!(
        parse_storage(r#"{"disk": {"path": "/srv/files"}}"#).expect("disk"),
        Storage::Disk {
            path: String::from("/srv/files")
        }
    );
    assert_eq!(
        parse_storage(r#"{"s3": {"region": "us-east-1", "bucket": "logs"}}"#).expect("s3"),
        Storage::S3 {
            bucket: String::from("logs"),
            region: String::from("us-east-1"),
        }
    );
}

#[test]
fn parse_storage_rejects_anything_but_one_backend() {
    for json in [
        r#"{"disk": {"path": "/a"}, "s3": {"bucket": "b", "region": "c"}}"#,
        r#""disk""#,
        r#""ftp""#,
        r#"{}"#,
    ] {
        assert!(parse_storage(json).is_err(), "{json} should be rejected");
    }
}

// ---------------------------------------------------------------------------
// Recipients: untagged
// ---------------------------------------------------------------------------

#[test]
fn parse_recipients_accepts_one_address_or_a_list() {
    assert_eq!(
        parse_recipients(r#""ada@example.com""#).expect("one"),
        Recipients::One(String::from("ada@example.com"))
    );
    assert_eq!(
        parse_recipients(r#"["ada@example.com", "grace@example.com"]"#).expect("many"),
        Recipients::Many(channels(&["ada@example.com", "grace@example.com"]))
    );
}

#[test]
fn parse_recipients_rejects_other_shapes() {
    for json in [
        "42",
        r#"{"to": "ada@example.com"}"#,
        r#"["ada@example.com", 7]"#,
    ] {
        let error = parse_recipients(json).expect_err(json);
        assert!(error.is_data(), "{json}: {error}");
    }
}

#[test]
fn recipients_list_every_address() {
    assert_eq!(
        Recipients::One(String::from("ada@example.com")).to_vec(),
        ["ada@example.com"]
    );
    assert_eq!(
        Recipients::Many(channels(&["a@x.io", "b@x.io"])).to_vec(),
        ["a@x.io", "b@x.io"]
    );
    assert!(Recipients::Many(Vec::new()).to_vec().is_empty());
}
