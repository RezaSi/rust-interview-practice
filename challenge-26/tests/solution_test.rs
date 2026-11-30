use std::alloc::{GlobalAlloc, Layout, System};
use std::borrow::Cow;
use std::cell::Cell;

use challenge_26::{
    LogEntry, extract_emails, extract_urls, is_valid_phone, mask_credit_card, parse_log_entry,
};

thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

/// Counts allocations per thread, so that `regexes_are_compiled_once` can
/// tell a regex built once from one built on every call.
struct CountingAllocator;

// SAFETY: every call is forwarded unchanged to the system allocator; the only
// extra work is bumping a thread-local counter, which doesn't allocate.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

fn count_allocations(f: impl FnOnce()) -> usize {
    let before = ALLOCATIONS.with(Cell::get);
    f();
    ALLOCATIONS.with(Cell::get) - before
}

#[test]
fn extract_emails_examples() {
    let cases: &[(&str, &[&str])] = &[
        (
            "Contact us at support@example.com or sales@company.co.uk for more info.",
            &["support@example.com", "sales@company.co.uk"],
        ),
        ("There are no email addresses in this text.", &[]),
        (
            "Valid: user@domain.com, invalid: user@, also invalid: @domain.com, another valid: name.surname+tag@domain-name.co",
            &["user@domain.com", "name.surname+tag@domain-name.co"],
        ),
        (
            "Contact admin@server.department.company.com or user@subdomain.example.org",
            &[
                "admin@server.department.company.com",
                "user@subdomain.example.org",
            ],
        ),
        (
            "<p>Please contact <a href='mailto:info@example.com'>info@example.com</a> for support.</p>",
            &["info@example.com", "info@example.com"],
        ),
        (
            "Write to Bob.Smith@Example.COM.",
            &["Bob.Smith@Example.COM"],
        ),
        ("Not addresses: a@b.c, user@localhost, @@", &[]),
    ];
    for &(text, expected) in cases {
        assert_eq!(extract_emails(text), expected, "extract_emails({text:?})");
    }
}

#[test]
fn is_valid_phone_examples() {
    assert!(is_valid_phone("(555) 123-4567"));
    assert!(is_valid_phone("(000) 000-0000"));
    for phone in [
        "555 123-4567",
        "555-123-4567",
        "(555) 123-45678",
        "(555) ABC-DEFG",
        "(555)123-4567",
        "1(555) 123-4567",
        " (555) 123-4567",
        "(555) 123-4567 ",
        "",
    ] {
        assert!(!is_valid_phone(phone), "is_valid_phone({phone:?})");
    }
}

#[test]
fn is_valid_phone_wants_ascii_digits() {
    // Full-width and Arabic-Indic digits are digits in Unicode, and \d in the
    // regex crate matches them.
    for phone in ["(５５５) １２３-４５６７", "(٥٥٥) ١٢٣-٤٥٦٧"] {
        assert!(
            !is_valid_phone(phone),
            "is_valid_phone({phone:?}): only the digits 0 to 9 count"
        );
    }
}

#[test]
fn mask_credit_card_examples() {
    for (card, expected) in [
        ("1234-5678-9012-3456", "XXXX-XXXX-XXXX-3456"),
        ("1234567890123456", "XXXXXXXXXXXX3456"),
        ("1234 5678 9012 3456", "XXXX XXXX XXXX 3456"),
        ("XXXX-XXXX-XXXX-3456", "XXXX-XXXX-XXXX-3456"),
        ("1234-5678", "XXXX-5678"),
        ("123", "123"),
        ("", ""),
    ] {
        assert_eq!(
            mask_credit_card(card),
            expected,
            "mask_credit_card({card:?})"
        );
    }
}

#[test]
fn mask_credit_card_borrows_when_nothing_changes() {
    for card in ["XXXX-XXXX-XXXX-3456", "3456", "", "no digits"] {
        assert!(
            matches!(mask_credit_card(card), Cow::Borrowed(_)),
            "mask_credit_card({card:?}) has nothing to mask, so it should return Cow::Borrowed"
        );
    }
}

#[test]
fn parse_log_entry_examples() {
    assert_eq!(
        parse_log_entry("2023-11-15 14:23:45 INFO Server started on port 8080"),
        Some(LogEntry {
            date: "2023-11-15",
            time: "14:23:45",
            level: "INFO",
            message: "Server started on port 8080",
        })
    );
    assert_eq!(
        parse_log_entry("2023-11-15 14:24:12 ERROR Failed to connect to database: timeout"),
        Some(LogEntry {
            date: "2023-11-15",
            time: "14:24:12",
            level: "ERROR",
            message: "Failed to connect to database: timeout",
        })
    );
    assert_eq!(
        parse_log_entry("2023-11-15 14:25:01 WARNING High memory usage: 85%"),
        Some(LogEntry {
            date: "2023-11-15",
            time: "14:25:01",
            level: "WARNING",
            message: "High memory usage: 85%",
        })
    );
}

#[test]
fn parse_log_entry_rejects_other_formats() {
    for line in [
        "Invalid log format",
        "",
        "2023-11-15 14:23:45 INFO",
        "2023-11-15 14:23:45 INFO ",
        "2023-11-15 14:23 INFO Server started",
        "2023/11/15 14:23:45 INFO Server started",
        "2023-11-15 14:23:45 info Server started",
        "2023-11-15  14:23:45 INFO Server started",
        "[2023-11-15 14:23:45] INFO Server started",
        "Log: 2023-11-15 14:23:45 INFO Server started",
        "２０２３-１１-１５ 14:23:45 INFO Server started",
    ] {
        assert_eq!(parse_log_entry(line), None, "parse_log_entry({line:?})");
    }
}

#[test]
fn extract_urls_examples() {
    let cases: &[(&str, &[&str])] = &[
        (
            "Visit https://golang.org and http://example.com/page?q=123 for more information.",
            &["https://golang.org", "http://example.com/page?q=123"],
        ),
        ("There are no URLs in this text.", &[]),
        (
            "Check out https://user:pass@example.com:8080/path/to/page?query=value#section and http://localhost:3000",
            &[
                "https://user:pass@example.com:8080/path/to/page?query=value#section",
                "http://localhost:3000",
            ],
        ),
        (
            "URLs can be in brackets (https://example.org) or [http://domain.com]",
            &["https://example.org", "http://domain.com"],
        ),
        (
            "Visit https://example.com, https://example.org, https://example.net, and https://example.co.uk",
            &[
                "https://example.com",
                "https://example.org",
                "https://example.net",
                "https://example.co.uk",
            ],
        ),
        (
            "<a href='https://example.com'>Link</a> and <img src='http://example.org/image.jpg'>",
            &["https://example.com", "http://example.org/image.jpg"],
        ),
    ];
    for &(text, expected) in cases {
        assert_eq!(extract_urls(text), expected, "extract_urls({text:?})");
    }
}

#[test]
fn extract_urls_leaves_out_surrounding_punctuation() {
    let cases: &[(&str, &[&str])] = &[
        (
            "The docs are at https://doc.rust-lang.org/std/. Read them!",
            &["https://doc.rust-lang.org/std/"],
        ),
        (
            "Is it https://example.com? Or https://example.org!",
            &["https://example.com", "https://example.org"],
        ),
        (
            "See \"https://example.com/a.html\"; then <https://example.com/b>.",
            &["https://example.com/a.html", "https://example.com/b"],
        ),
        (
            "ftp://example.com and mailto:me@example.com aren't web URLs",
            &[],
        ),
    ];
    for &(text, expected) in cases {
        assert_eq!(extract_urls(text), expected, "extract_urls({text:?})");
    }
}

#[test]
fn regexes_are_compiled_once() {
    let calls: [(&str, &dyn Fn()); 5] = [
        ("extract_emails", &|| {
            let _ = extract_emails("Mail sales@company.co.uk or support@example.com");
        }),
        ("is_valid_phone", &|| {
            let _ = is_valid_phone("(555) 123-4567");
        }),
        ("mask_credit_card", &|| {
            let _ = mask_credit_card("1234-5678-9012-3456");
        }),
        ("parse_log_entry", &|| {
            let _ = parse_log_entry("2023-11-15 14:23:45 INFO Server started");
        }),
        ("extract_urls", &|| {
            let _ = extract_urls("Visit https://example.com and http://example.org/page");
        }),
    ];
    for (name, call) in calls {
        // The first call is allowed to build whatever it needs.
        call();
        let allocations = count_allocations(|| {
            for _ in 0..100 {
                call();
            }
        });
        // A reused regex needs at most one or two allocations per call, for
        // the result. Compiling one takes hundreds.
        assert!(
            allocations <= 3_000,
            "{name} allocated {allocations} times in 100 calls; is it compiling its regex on every call?"
        );
    }
}
