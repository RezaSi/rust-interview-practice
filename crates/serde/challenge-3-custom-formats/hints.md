# Hints for Custom Formats

## Hint 1: Parse Durations by Hand
Walk the string: take the digits at the front, then the unit after them, and repeat until nothing is left. Check for `ms` before `m`, or `5ms` reads as five minutes followed by a stray `s`. To enforce the order, give the units positions (h is 0, m is 1, s is 2, ms is 3) and reject a unit whose position isn't greater than the last one's. Add up milliseconds with `checked_mul` and `checked_add`; a plain `*` panics on overflow in a debug build.

## Hint 2: One Field, Another Format
`#[serde(with = "duration_text")]` on a field makes serde call `duration_text::serialize` and `duration_text::deserialize` for it, two functions in a module you write:

```rust
mod duration_text {
    pub fn serialize<S: Serializer>(value: &Duration, serializer: S) -> Result<S::Ok, S::Error>;
    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Duration, D::Error>;
}
```

Inside, serialize the formatted string with `serializer.serialize_str`, and deserialize a `String` first, then parse it. The checksum works the same way with a second module.

## Hint 3: Turning Your Errors Into Serde's
Inside `deserialize`, a `DurationError` has to become a `D::Error`. `serde::de::Error::custom` builds one from anything that implements `Display`, which keeps your message: `parse_duration(&text).map_err(serde::de::Error::custom)`.

## Hint 4: Validation at the Door
`#[serde(try_from = "String")]` on `Email` makes serde deserialize a `String` and then call `Email::try_from`; an `Err` becomes a deserialization error with the error's `Display` as its message. For writing, `#[serde(into = "String")]` needs `impl From<Email> for String`, and the type has to be `Clone`.

## Hint 5: A Type That Accepts Two Shapes
`Color` needs hand-written `Serialize` and `Deserialize` impls. Serializing is one call, `serializer.serialize_str(&format!("#{:02x}{:02x}{:02x}", ...))`. For deserializing, write a `Visitor` with `visit_str` for `"#rrggbb"` and `visit_seq` for `[r, g, b]`, and call `deserializer.deserialize_any(ColorVisitor)`: with `deserialize_any`, the input decides which `visit_` method serde calls.

## Hint 6: Errors That Read Like Serde's
`serde::de::Error` has constructors for the usual problems: `invalid_value(Unexpected::Str(text), &self)` for a string that isn't a color, `invalid_length(n, &self)` when the array runs out after `n` elements. Passing the visitor as `&self` puts its `expecting` text into the message. For input that's neither a string nor an array, you don't need to do anything: the default `visit_` methods already return an `invalid type` error. Watch out for `u8::from_str_radix`, which accepts a leading `+`; check that every character is a hex digit first.
