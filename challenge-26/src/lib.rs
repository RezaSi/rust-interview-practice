use std::borrow::Cow;

/// One line of a log, split into its parts. The fields borrow from the line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogEntry<'a> {
    pub date: &'a str,
    pub time: &'a str,
    pub level: &'a str,
    pub message: &'a str,
}

/// Every email address in `text`, in order.
pub fn extract_emails(text: &str) -> Vec<&str> {
    todo!("find the email addresses in {text:?}")
}

/// Whether `phone` is exactly a phone number written as `(555) 123-4567`.
pub fn is_valid_phone(phone: &str) -> bool {
    todo!("check whether {phone:?} looks like (555) 123-4567")
}

/// `card_number` with every digit except the last four replaced by `X`.
pub fn mask_credit_card(card_number: &str) -> Cow<'_, str> {
    todo!("mask the digits of {card_number:?}")
}

/// Splits a line like `2023-11-15 14:23:45 INFO Server started` into its
/// parts, or `None` if it isn't in that format.
pub fn parse_log_entry(line: &str) -> Option<LogEntry<'_>> {
    todo!("parse the log line {line:?}")
}

/// Every http and https URL in `text`, in order.
pub fn extract_urls(text: &str) -> Vec<&str> {
    todo!("find the URLs in {text:?}")
}
