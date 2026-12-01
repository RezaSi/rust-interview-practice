use std::time::Duration;

use serde_challenge_3::{
    Color, DurationError, Email, InvalidEmail, Job, format_duration, job_to_json, parse_duration,
    parse_job,
};
use serde_json::{Value, json};

fn ms(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

fn email(address: &str) -> Email {
    Email::try_from(address.to_string()).unwrap_or_else(|error| panic!("{error}"))
}

fn backup_job() -> Job {
    Job {
        name: String::from("nightly-backup"),
        timeout: Duration::from_secs(5_400),
        retry_delay: ms(250),
        owner: email("ops@example.com"),
        color: Color {
            r: 255,
            g: 136,
            b: 0,
        },
        checksum: vec![0x9f, 0x86, 0xd0, 0x81],
    }
}

const BACKUP_JOB: &str = r##"{
    "name": "nightly-backup",
    "timeout": "1h30m",
    "retryDelay": "250ms",
    "owner": "ops@example.com",
    "color": "#ff8800",
    "checksum": "9f86d081"
}"##;

/// The backup job's JSON with one field replaced.
fn backup_job_with(field: &str, value: Value) -> String {
    let mut job: Value = serde_json::from_str(BACKUP_JOB).expect("valid JSON");
    job[field] = value;
    job.to_string()
}

// ---------------------------------------------------------------------------
// Durations
// ---------------------------------------------------------------------------

#[test]
fn format_duration_writes_the_largest_units_first() {
    let cases = [
        (Duration::from_secs(5_400), "1h30m"),
        (Duration::from_secs(45), "45s"),
        (ms(250), "250ms"),
        (Duration::from_secs(90), "1m30s"),
        (Duration::from_secs(3_600), "1h"),
        (Duration::from_secs(3_661) + ms(5), "1h1m1s5ms"),
        (Duration::from_secs(100 * 3_600), "100h"),
    ];
    for (duration, expected) in cases {
        assert_eq!(format_duration(duration), expected, "{duration:?}");
    }
}

#[test]
fn format_duration_writes_zero_as_0s_and_drops_what_is_below_a_millisecond() {
    assert_eq!(format_duration(Duration::ZERO), "0s");
    assert_eq!(format_duration(Duration::from_micros(999)), "0s");
    assert_eq!(format_duration(Duration::from_micros(1_500)), "1ms");
}

#[test]
fn parse_duration_reads_every_unit() {
    let cases = [
        ("1h30m", Duration::from_secs(5_400)),
        ("90m", Duration::from_secs(5_400)),
        ("45s", Duration::from_secs(45)),
        ("250ms", ms(250)),
        ("1h0m5s", Duration::from_secs(3_605)),
        ("2h3m4s5ms", Duration::from_secs(7_384) + ms(5)),
        ("0s", Duration::ZERO),
        ("1000000h", Duration::from_secs(3_600_000_000)),
    ];
    for (text, expected) in cases {
        assert_eq!(parse_duration(text), Ok(expected), "{text}");
    }
}

#[test]
fn parse_duration_tells_minutes_from_milliseconds() {
    assert_eq!(parse_duration("5m"), Ok(Duration::from_secs(300)));
    assert_eq!(parse_duration("5ms"), Ok(ms(5)));
    assert_eq!(parse_duration("1m5ms"), Ok(ms(60_005)));
}

#[test]
fn parse_duration_rejects_malformed_text() {
    for text in [
        "", "1x", "h", "30", "1h30", "1h1h", "30m1h", "1ms1s", "1.5h", "-1s", "+1s", " 1s", "1s ",
        "1 h", "1H", "ms", "1hm",
    ] {
        assert_eq!(
            parse_duration(text),
            Err(DurationError(text.to_string())),
            "{text:?}"
        );
    }
}

#[test]
fn parse_duration_rejects_durations_too_large_to_hold() {
    for text in [
        "18446744073709551616s",
        "5124095576030432h",
        "99999999999999999999ms",
    ] {
        assert_eq!(
            parse_duration(text),
            Err(DurationError(text.to_string())),
            "{text}"
        );
    }
}

#[test]
fn durations_survive_a_round_trip() {
    let mut millis = 1_u64;
    for _ in 0..20 {
        let duration = ms(millis);
        let text = format_duration(duration);
        assert_eq!(parse_duration(&text), Ok(duration), "{text}");
        millis = millis * 7 + 3;
    }
}

// ---------------------------------------------------------------------------
// Email addresses
// ---------------------------------------------------------------------------

#[test]
fn email_accepts_ordinary_addresses() {
    for address in ["ops@example.com", "a.b+tag@mail.example.org", "x@y.io"] {
        let email = Email::try_from(address.to_string());
        assert_eq!(email.as_ref().map(Email::as_str), Ok(address));
    }
}

#[test]
fn email_rejects_malformed_addresses() {
    for address in [
        "",
        "ops",
        "@example.com",
        "ops@",
        "ops@@example.com",
        "ops@example",
        "ops@.com",
        "ops@example.",
        "op s@example.com",
        "ops@example.com\n",
    ] {
        assert_eq!(
            Email::try_from(address.to_string()),
            Err(InvalidEmail(address.to_string())),
            "{address:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// Jobs
// ---------------------------------------------------------------------------

#[test]
fn parse_job_reads_every_custom_format() {
    assert_eq!(parse_job(BACKUP_JOB).expect("a valid job"), backup_job());
}

#[test]
fn parse_job_reads_a_color_written_as_an_array() {
    let job = parse_job(&backup_job_with("color", json!([255, 136, 0]))).expect("an array");
    assert_eq!(
        job.color,
        Color {
            r: 255,
            g: 136,
            b: 0
        }
    );
}

#[test]
fn parse_job_accepts_capital_hex_digits() {
    let json = backup_job_with("color", json!("#FF8800"));
    let json = {
        let mut job: Value = serde_json::from_str(&json).expect("valid JSON");
        job["checksum"] = json!("9F86D081");
        job.to_string()
    };
    assert_eq!(parse_job(&json).expect("capital letters"), backup_job());
}

#[test]
fn parse_job_rejects_a_bad_duration_and_says_why() {
    let error = parse_job(&backup_job_with("timeout", json!("1x"))).expect_err("1x");
    assert!(
        error.to_string().contains("invalid duration `1x`"),
        "{error}"
    );
    let error = parse_job(&backup_job_with("retryDelay", json!(250))).expect_err("a number");
    assert!(error.is_data(), "{error}");
}

#[test]
fn parse_job_rejects_a_bad_owner_and_says_why() {
    let error = parse_job(&backup_job_with("owner", json!("ops"))).expect_err("no domain");
    assert!(
        error.to_string().contains("invalid email address `ops`"),
        "{error}"
    );
}

#[test]
fn parse_job_rejects_bad_colors() {
    for color in [
        json!("#ff88"),
        json!("ff8800"),
        json!("#ff88001"),
        json!("#gg8800"),
        json!("#+f+f+f"),
        json!([255, 136]),
        json!([255, 136, 0, 1]),
        json!([256, 0, 0]),
        json!([-1, 0, 0]),
        json!(16744448),
        json!({"r": 255, "g": 136, "b": 0}),
    ] {
        let result = parse_job(&backup_job_with("color", color.clone()));
        assert!(result.is_err(), "{color} isn't a color: {result:?}");
    }
}

#[test]
fn parse_job_says_what_is_wrong_with_a_color() {
    for (color, problem) in [
        (json!([255, 136]), "invalid length 2"),
        (json!("#ff88"), "invalid value: string \"#ff88\""),
        (json!(42), "invalid type: integer `42`"),
    ] {
        let error = parse_job(&backup_job_with("color", color.clone())).expect_err("a bad color");
        assert!(
            error.to_string().contains(problem),
            "the error for {color} should say {problem:?}, got: {error}"
        );
    }
}

#[test]
fn parse_job_rejects_bad_checksums() {
    for checksum in [
        json!("9f86d08"),
        json!("zz"),
        json!("+f"),
        json!([159, 134]),
    ] {
        let result = parse_job(&backup_job_with("checksum", checksum.clone()));
        assert!(result.is_err(), "{checksum} isn't hex: {result:?}");
    }
}

#[test]
fn job_to_json_writes_every_custom_format() {
    let job = Job {
        timeout: Duration::from_secs(90),
        color: Color {
            r: 10,
            g: 171,
            b: 255,
        },
        checksum: vec![0x00, 0xab, 0x0f],
        ..backup_job()
    };
    let json: Value = serde_json::from_str(&job_to_json(&job)).expect("valid JSON");
    assert_eq!(
        json,
        json!({
            "name": "nightly-backup",
            "timeout": "1m30s",
            "retryDelay": "250ms",
            "owner": "ops@example.com",
            "color": "#0aabff",
            "checksum": "00ab0f",
        })
    );
}

#[test]
fn jobs_survive_a_round_trip() {
    let quick = Job {
        name: String::from("ping"),
        timeout: Duration::ZERO,
        retry_delay: Duration::from_secs(3_600 * 24),
        owner: email("a.b+tag@mail.example.org"),
        color: Color { r: 0, g: 0, b: 0 },
        checksum: Vec::new(),
    };
    for job in [backup_job(), quick] {
        let json = job_to_json(&job);
        assert_eq!(parse_job(&json).expect(&json), job, "{json}");
    }
}
