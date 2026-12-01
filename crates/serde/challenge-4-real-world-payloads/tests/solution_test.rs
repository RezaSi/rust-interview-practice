use std::borrow::Cow;
use std::collections::BTreeMap;

use serde_challenge_4::{
    Level, LogRecord, count_levels, parse_delivery, parse_export, parse_record,
};
use serde_json::{Value, json};

/// Whether `part` points into `text`'s memory, meaning it was borrowed from
/// `text` rather than copied.
fn borrowed_from(text: &str, part: &str) -> bool {
    text.as_bytes().as_ptr_range().contains(&part.as_ptr())
}

fn fields(value: Value) -> BTreeMap<String, Value> {
    match value {
        Value::Object(map) => map.into_iter().collect(),
        other => panic!("expected an object, got {other}"),
    }
}

// ---------------------------------------------------------------------------
// One record
// ---------------------------------------------------------------------------

#[test]
fn parse_record_reads_the_known_fields() {
    let line =
        r#"{"ts": 1700000000, "level": "info", "service": "checkout", "msg": "order placed"}"#;
    assert_eq!(
        parse_record(line).expect("a valid record"),
        LogRecord {
            timestamp: 1_700_000_000,
            level: Level::Info,
            service: "checkout",
            message: Cow::Borrowed("order placed"),
            fields: BTreeMap::new(),
        }
    );
}

#[test]
fn parse_record_accepts_the_older_field_names() {
    let line =
        r#"{"time": 1600000000, "level": "warning", "service": "billing", "message": "retrying"}"#;
    let record = parse_record(line).expect("a record in the old format");
    assert_eq!(record.timestamp, 1_600_000_000);
    assert_eq!(record.level, Level::Warn);
    assert_eq!(record.message, "retrying");
    assert!(record.fields.is_empty(), "{:?}", record.fields);
}

#[test]
fn parse_record_reads_every_level() {
    for (name, level) in [
        ("trace", Level::Trace),
        ("debug", Level::Debug),
        ("info", Level::Info),
        ("warn", Level::Warn),
        ("error", Level::Error),
    ] {
        let line = format!(r#"{{"ts": 1, "level": "{name}", "service": "s", "msg": "m"}}"#);
        assert_eq!(
            parse_record(&line).map(|record| record.level).ok(),
            Some(level),
            "{name}"
        );
    }
}

#[test]
fn parse_record_keeps_every_other_field() {
    let line = r#"{"ts": 1, "level": "error", "service": "api", "msg": "timeout",
        "user": {"id": 7, "plan": "pro"}, "durationMs": 30012, "tags": ["slow", "db"], "retry": null}"#;
    let record = parse_record(line).expect("a record with extra fields");
    assert_eq!(
        record.fields,
        fields(json!({
            "user": {"id": 7, "plan": "pro"},
            "durationMs": 30012,
            "tags": ["slow", "db"],
            "retry": null,
        }))
    );
}

#[test]
fn parse_record_needs_the_known_fields() {
    for (line, problem) in [
        (
            r#"{"level": "info", "service": "s", "msg": "m"}"#,
            "missing field `ts`",
        ),
        (
            r#"{"ts": 1, "service": "s", "msg": "m"}"#,
            "missing field `level`",
        ),
        (
            r#"{"ts": 1, "level": "info", "msg": "m"}"#,
            "missing field `service`",
        ),
        (
            r#"{"ts": 1, "level": "info", "service": "s"}"#,
            "missing field `msg`",
        ),
        (
            r#"{"ts": 1, "level": "fatal", "service": "s", "msg": "m"}"#,
            "unknown variant `fatal`",
        ),
    ] {
        let error = parse_record(line).expect_err(line);
        assert!(
            error.to_string().contains(problem),
            "{line} should fail with {problem:?}, got: {error}"
        );
    }
}

// ---------------------------------------------------------------------------
// Borrowing
// ---------------------------------------------------------------------------

#[test]
fn parse_record_borrows_the_service_name() {
    let line = r#"{"ts": 1, "level": "info", "service": "checkout", "msg": "ok"}"#;
    let record = parse_record(line).expect("a valid record");
    assert!(
        borrowed_from(line, record.service),
        "the service name should point into the line, not into a copy"
    );

    let line = r#"{"ts": 1, "level": "info", "service": "check\"out", "msg": "ok"}"#;
    let error = parse_record(line).expect_err("an escaped quote can't be borrowed");
    assert!(
        error.to_string().contains("expected a borrowed string"),
        "{error}"
    );
}

#[test]
fn parse_record_borrows_the_message_when_it_has_no_escapes() {
    let line = r#"{"ts": 1, "level": "info", "service": "api", "msg": "user signed in"}"#;
    let record = parse_record(line).expect("a valid record");
    match &record.message {
        Cow::Borrowed(message) => assert!(borrowed_from(line, message)),
        Cow::Owned(message) => panic!("{message:?} was copied; it could have been borrowed"),
    }

    let line =
        r#"{"ts": 1, "level": "info", "service": "api", "msg": "line one\nline two \u00e9"}"#;
    let record = parse_record(line).expect("a message with escapes");
    assert!(
        matches!(record.message, Cow::Owned(_)),
        "{:?}",
        record.message
    );
    assert_eq!(record.message, "line one\nline two \u{e9}");
}

// ---------------------------------------------------------------------------
// Exports
// ---------------------------------------------------------------------------

#[test]
fn parse_export_reads_one_record_per_line() {
    let input = concat!(
        r#"{"ts": 1, "level": "info", "service": "api", "msg": "started"}"#,
        "\n",
        r#"{"ts": 2, "level": "debug", "service": "api", "msg": "cache warm", "entries": 1200}"#,
        "\n",
        r#"{"ts": 3, "level": "error", "service": "worker", "msg": "crashed"}"#,
        "\n",
    );
    let export = parse_export(input);
    assert!(export.errors.is_empty(), "{:?}", export.errors);
    let summary: Vec<_> = export
        .records
        .iter()
        .map(|record| (record.timestamp, record.service))
        .collect();
    assert_eq!(summary, [(1, "api"), (2, "api"), (3, "worker")]);
    assert!(
        export
            .records
            .iter()
            .all(|record| borrowed_from(input, record.service)),
        "records should borrow from the input"
    );
}

#[test]
fn parse_export_skips_blank_lines_but_counts_them() {
    let input = "\n{\"ts\": 1, \"level\": \"info\", \"service\": \"a\", \"msg\": \"m\"}\n   \n\n{\"ts\": 2, \"level\": \"info\"}\n";
    let export = parse_export(input);
    assert_eq!(export.records.len(), 1);
    let lines: Vec<usize> = export.errors.iter().map(|(line, _)| *line).collect();
    assert_eq!(lines, [5], "{:?}", export.errors);
}

#[test]
fn parse_export_reports_bad_lines_and_keeps_going() {
    let input = [
        r#"{"ts": 1, "level": "info", "service": "api", "msg": "one"}"#,
        r#"{"ts": 2, "level": "info", "#,
        r#"{"ts": 3, "level": "info", "service": "api", "msg": "three"}"#,
        r#"{"ts": 4, "level": "info", "msg": "four"}"#,
        r#"not json at all"#,
        r#"{"ts": 6, "level": "info", "service": "api", "msg": "six"}"#,
    ]
    .join("\n");
    let export = parse_export(&input);
    let timestamps: Vec<u64> = export
        .records
        .iter()
        .map(|record| record.timestamp)
        .collect();
    assert_eq!(timestamps, [1, 3, 6]);
    let lines: Vec<usize> = export.errors.iter().map(|(line, _)| *line).collect();
    assert_eq!(lines, [2, 4, 5]);
    assert!(
        export.errors[0].1.contains("EOF while parsing"),
        "{:?}",
        export.errors[0]
    );
    assert!(
        export.errors[1].1.contains("missing field `service`"),
        "{:?}",
        export.errors[1]
    );
}

#[test]
fn parse_export_handles_windows_line_endings() {
    let input = "{\"ts\": 1, \"level\": \"info\", \"service\": \"a\", \"msg\": \"m\"}\r\n\r\n{\"ts\": 2, \"level\": \"warn\", \"service\": \"b\", \"msg\": \"n\"}\r\n";
    let export = parse_export(input);
    assert!(export.errors.is_empty(), "{:?}", export.errors);
    assert_eq!(export.records.len(), 2);
}

// ---------------------------------------------------------------------------
// Counting levels
// ---------------------------------------------------------------------------

#[test]
fn count_levels_counts_every_level() {
    let input = [
        r#"{"ts": 1, "level": "info", "service": "a", "msg": "m"}"#,
        r#"{"ts": 2, "level": "error", "service": "a", "msg": "m"}"#,
        r#"{"ts": 3, "level": "info", "service": "b", "msg": "m"}"#,
        r#"{"ts": 4, "level": "warning", "service": "b", "msg": "m"}"#,
    ]
    .join("\n");
    assert_eq!(
        count_levels(&input),
        BTreeMap::from([(Level::Info, 2), (Level::Warn, 1), (Level::Error, 1)])
    );
}

#[test]
fn count_levels_only_needs_the_level() {
    let input = [
        // Broken as records, fine for counting.
        r#"{"ts": "yesterday", "level": "error", "service": 42}"#,
        r#"{"level": "error"}"#,
        r#"{"level": "debug", "payload": {"deeply": {"nested": [1, 2, {"x": null}]}}}"#,
        // No known level, or not JSON at all: skipped.
        r#"{"ts": 1, "service": "a", "msg": "m"}"#,
        r#"{"level": "fatal"}"#,
        r#"{"level": "info""#,
        "",
        "garbage",
    ]
    .join("\n");
    assert_eq!(
        count_levels(&input),
        BTreeMap::from([(Level::Debug, 1), (Level::Error, 2)])
    );
}

// ---------------------------------------------------------------------------
// Webhook deliveries
// ---------------------------------------------------------------------------

#[test]
fn parse_delivery_keeps_the_payload_exactly_as_sent() {
    let payload = r#"{ "zeta": 1.0,  "alpha": [1e3, 12345678901234567890123, -0.0],
      "text": "caf\u00e9" }"#;
    let json = format!(r#"{{"id": "dlv_1", "event": "order.created", "payload": {payload}}}"#);
    let delivery = parse_delivery(&json).expect("a valid delivery");
    assert_eq!(delivery.id, "dlv_1");
    assert_eq!(delivery.event, "order.created");
    assert_eq!(
        delivery.payload.get(),
        payload,
        "the payload should be the exact text that was sent"
    );
    assert!(borrowed_from(&json, delivery.payload.get()));
}

#[test]
fn parse_delivery_accepts_any_payload() {
    for payload in [r#""just text""#, "[1, 2, 3]", "null", "42", "true"] {
        let json = format!(r#"{{"id": "d", "event": "e", "payload": {payload}}}"#);
        let delivery = parse_delivery(&json).expect(&json);
        assert_eq!(delivery.payload.get(), payload);
    }
}

#[test]
fn parse_delivery_rejects_a_broken_or_missing_payload() {
    let error = parse_delivery(r#"{"id": "d", "event": "e", "payload": {"a": }}"#)
        .expect_err("the payload isn't valid JSON");
    assert!(error.is_syntax(), "{error}");
    let error = parse_delivery(r#"{"id": "d", "event": "e"}"#).expect_err("no payload");
    assert!(
        error.to_string().contains("missing field `payload`"),
        "{error}"
    );
}
