# Learning Materials for Custom Formats

## A Ladder of Tools

When derive's output isn't what a format needs, there are several ways to change it, from cheapest to most work:

1. **An attribute** like `rename`, `default` or `skip_serializing_if`, covered in challenge 1.
2. **`#[serde(with = "module")]`** on one field, when only that field needs a different format.
3. **`#[serde(try_from = "T")]` and `#[serde(into = "T")]`** on a type, to go through another type that serde already knows, with a check on the way in.
4. **A hand-written `Serialize` or `Deserialize`** for full control, such as accepting several shapes.

Start at the top and go down only when you need to.

## `with`: Another Format for One Field

```rust
#[derive(Serialize, Deserialize)]
struct Reading {
    #[serde(with = "unix_seconds")]
    taken_at: SystemTime,
}

mod unix_seconds {
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(time: &SystemTime, serializer: S) -> Result<S::Ok, S::Error> {
        let seconds = time.duration_since(UNIX_EPOCH).map_err(serde::ser::Error::custom)?;
        serializer.serialize_u64(seconds.as_secs())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<SystemTime, D::Error> {
        let seconds = u64::deserialize(deserializer)?;
        Ok(UNIX_EPOCH + Duration::from_secs(seconds))
    }
}
```

The module just needs a `serialize` and a `deserialize` function with these signatures. `serialize_with` and `deserialize_with` name a single function when you only need one direction.

The pattern inside `deserialize` is almost always the same: deserialize something serde already understands, here a `u64`, often a `String`, then convert it, turning any failure into the deserializer's error type.

## Errors Inside Serde Code

`Deserializer` and `Serializer` each have their own error type, and you can't return your own error from inside them. Both error traits have constructors instead:

- `serde::de::Error::custom(message)` takes anything that implements `Display`, so `.map_err(serde::de::Error::custom)` keeps your error's message.
- `invalid_value`, `invalid_type`, `invalid_length`, `missing_field` and `unknown_variant` build serde's standard messages, like `invalid length 2, expected a color as "#rrggbb" or [r, g, b]`. Use them when they fit: errors then read the same as the ones derive produces.

serde_json adds the line and column to whatever you return.

## `try_from` and `into`: Validation at the Boundary

A newtype that can only hold valid values, often called "parse, don't validate", puts the check in one place. Every function that receives an `Email` knows it's already been checked. Serde can use that same check:

```rust
#[derive(Clone, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Port(u16);

impl TryFrom<String> for Port { /* parse, check the range, or return an error */ }
impl From<Port> for String { /* ... */ }
```

With `try_from = "String"`, serde deserializes a `String` and calls `Port::try_from`; an `Err` becomes a deserialization error, with the error's `Display` text as the message. `into = "String"` does the reverse when serializing, and needs the type to be `Clone`. `from = "T"` exists too, for conversions that can't fail.

Keep the field private, as `Email(String)` does, so that `try_from` really is the only way in.

## Implementing `Serialize`

Serializing by hand is usually short, because you only need to call one method on the serializer:

```rust
impl Serialize for Version {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&format_args!("{}.{}.{}", self.major, self.minor, self.patch))
    }
}
```

`collect_str` writes anything that implements `Display` without building a `String` first; `serialize_str(&format!(...))` works too.

## Implementing `Deserialize` With a `Visitor`

Deserializing is the other way around: you don't ask for data, you tell the deserializer what you'd like and hand it a `Visitor`, which it calls back with whatever it finds.

```rust
struct VersionVisitor;

impl<'de> Visitor<'de> for VersionVisitor {
    type Value = Version;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a version like \"1.2.3\" or [1, 2, 3]")
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<Version, E> {
        text.parse().map_err(|_| E::invalid_value(Unexpected::Str(text), &self))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Version, A::Error> {
        let major = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(0, &self))?;
        let minor = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(1, &self))?;
        let patch = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(2, &self))?;
        Ok(Version { major, minor, patch })
    }
}

impl<'de> Deserialize<'de> for Version {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(VersionVisitor)
    }
}
```

- `expecting` describes what the visitor accepts. It ends up in error messages, so write it for the person reading the error.
- Every `visit_` method you don't implement returns an `invalid type` error by default, so a visitor only implements the shapes it accepts.
- `deserialize_any` lets the input pick the method: a string calls `visit_str`, an array `visit_seq`. Formats that describe their own types, like JSON, support it. Formats that don't, like bincode, need a specific hint such as `deserialize_str`, which is one reason to prefer a single shape when the format is yours to design.
- `next_element` deserializes the next item as whatever type you ask for, here inferred from the struct's fields, so `[256, 0, 0]` fails with the usual out-of-range error for a `u8`.

## Careful Parsing

Text formats are where panics and silent acceptance hide:

- **Overflow.** `count * 3_600_000` panics in a debug build and wraps around in a release build when `count` is large. `checked_mul` and `checked_add` return `None` instead, which becomes a clean error.
- **Lenient helpers.** `u8::from_str_radix("+f", 16)` returns `Ok(15)`: integer parsing accepts a leading `+`. Check the characters yourself, for example with `is_ascii_hexdigit`, before handing them over.
- **Slicing strings.** `&text[at..at + 2]` panics if `at` isn't on a character boundary, which can happen with non-ASCII input. Checking that every byte is a hex digit first rules that out.
- **Prefixes.** When one unit is a prefix of another, like `m` and `ms`, test the longer one first.

## Coming from Go

- **Custom formats.** In Go, a type gets a custom JSON format by implementing `json.Marshaler` and `json.Unmarshaler`, which work on raw bytes: `UnmarshalJSON` receives the JSON text and usually calls `json.Unmarshal` again on it. Serde's `Visitor` receives values that are already parsed, and the same impl works for every format, not only JSON.
- **One field.** Go has no counterpart to `with`: to change the format of one `time.Duration` field you wrap it in a new type with its own `MarshalJSON`. In Rust the field keeps its type and the attribute picks the format.
- **Durations.** Go's `time.ParseDuration` reads strings like `1h30m` and also accepts decimals and signs, and `Duration.String()` writes `1h30m0s`. Rust's standard library has neither, which is why this challenge writes both; crates such as humantime do it in real code.
- **Validation.** A Go constructor like `NewEmail(s string) (Email, error)` is easy to bypass with a struct literal or a zero value. A Rust newtype with a private field and `try_from = "String"` can't be bypassed, by serde or by anyone else.

## Further Reading

- [Custom serialization](https://serde.rs/custom-serialization.html), [implementing Serialize](https://serde.rs/impl-serialize.html) and [implementing Deserialize](https://serde.rs/impl-deserialize.html), in the serde guide
- [Date in a custom format](https://serde.rs/custom-date-format.html), a complete `with` module
- [Either string or struct](https://serde.rs/string-or-struct.html), another type that accepts two shapes
- [`serde::de::Visitor`](https://docs.rs/serde/latest/serde/de/trait.Visitor.html) and [`serde::de::Error`](https://docs.rs/serde/latest/serde/de/trait.Error.html)
- [serde_with](https://docs.rs/serde_with/latest/serde_with/), ready-made `with` modules for common formats
