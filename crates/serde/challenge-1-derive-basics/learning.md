# Learning Materials for Derive Basics

## How Serde Fits Together

Serde splits serialization in two. Data types describe themselves by implementing `Serialize` and `Deserialize`, and formats such as serde_json, toml or bincode implement a `Serializer` and a `Deserializer`. Neither side knows about the other, which is why one derived struct can be read from JSON and written as TOML without changes.

The derive macros write the data-type half for your structs and enums at compile time. There's no reflection at runtime: the generated code is about what you'd write by hand.

## Reading and Writing JSON

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Point {
    x: i32,
    y: i32,
}

let point: Point = serde_json::from_str(r#"{"x": 1, "y": 2}"#)?;
let compact = serde_json::to_string(&point)?;        // {"x":1,"y":2}
let pretty = serde_json::to_string_pretty(&point)?;  // two-space indentation
```

`from_slice` and `from_reader` read from bytes and from any `io::Read`; `to_vec` and `to_writer` write the other way. The type to deserialize into comes from the annotation, so `let point: Point = ...` or `serde_json::from_str::<Point>(...)`.

Serializing to a string can fail in principle, for example for a map whose keys can't be written as strings, such as tuples. A plain struct of strings, numbers and vectors always succeeds. That makes `expect` with a reason acceptable there.

## Attributes That Change the Format

| Attribute | On | What it does |
|-----------|----|--------------|
| `rename_all = "camelCase"` | struct or enum | Renames every field or variant. Also `snake_case`, `kebab-case`, `lowercase`, `UPPERCASE`, `PascalCase`, `SCREAMING_SNAKE_CASE`. |
| `rename = "type"` | field or variant | Gives one field or variant its own name. |
| `alias = "user_name"` | field | Also accepts this name when reading. |
| `default` | field | A missing field gets `Default::default()`. |
| `default` | struct | Missing fields come from the struct's own `Default`. |
| `default = "path"` | field | A missing field gets the value `path()` returns. |
| `skip_serializing_if = "path"` | field | Leaves the field out when `path(&value)` returns `true`. |
| `skip` | field | Never reads or writes the field; it's filled with its `Default`. |
| `deny_unknown_fields` | struct | Makes unknown keys an error. |

Attributes combine: `#[serde(rename_all = "camelCase", default, deny_unknown_fields)]` is one line.

## Missing, Null and Present

JSON can say three things about a field: it's missing, it's `null`, or it has a value. Serde maps them like this:

- An `Option<T>` field that's missing or `null` becomes `None`, with no attribute needed.
- Any other missing field is an error, `missing field `name``, unless the field or the struct has `#[serde(default)]`.
- `None` is written as `null`, unless `skip_serializing_if = "Option::is_none"` leaves it out.

When the difference between missing and `null` matters, as in a PATCH request where `null` means "clear this field", one way is an `Option<Option<T>>` with a small custom deserializer; the serde_with crate has one ready-made. Challenge 3 of this track covers custom deserializers.

## Lenient or Strict

By default, unknown keys are ignored. That's right for responses from an API you don't control, which may add fields at any time. For files people edit by hand, like configuration, `deny_unknown_fields` turns a misspelled key into an error instead of a setting that silently does nothing.

## Errors

A `serde_json::Error` describes the problem and where it is:

```text
missing field `userName` at line 4 column 1
unknown variant `owner`, expected one of `admin`, `editor`, `viewer` at line 1 column 68
```

`error.line()` and `error.column()` give the position, and `error.classify()` says what kind of error it is: `Syntax` for broken JSON, `Data` for valid JSON that doesn't fit the type, `Eof` for input that ends too early, and `Io` for a failing reader. Parse straight into your type: going through a `Value` first and then calling `from_value` loses the positions, because a `Value` doesn't remember where it came from.

## JSON of Any Shape

`serde_json::Value` is an enum that can hold any JSON document: `Null`, `Bool`, `Number`, `String`, `Array` or `Object`. The `json!` macro builds one from JSON-like syntax:

```rust
use serde_json::{Value, json};

let order = json!({ "id": 42, "items": [{ "sku": "A-1", "qty": 2 }] });

assert_eq!(order["items"][0]["sku"], "A-1");       // indexing never panics...
assert_eq!(order["missing"]["field"], Value::Null); // ...a missing key gives Null
assert_eq!(order.get("missing"), None);             // get tells missing from null
assert_eq!(order.pointer("/items/0/qty"), Some(&json!(2)));
```

A JSON Pointer is a path of `/`-separated keys and array indexes. Because `/` separates the parts, a key containing `/` is written with `~1`, and `~` itself as `~0`: the key `a/b` is `/a~1b`.

Reach for `Value` when the shape really is unknown. When it's known, a struct is shorter to use, faster to parse, and turns a wrong shape into an error at the boundary instead of a `Null` deep in the code.

## Coming from Go

- **Struct tags become attributes.** `json:"userName,omitempty"` on each field becomes `#[serde(rename_all = "camelCase")]` once on the struct, plus `skip_serializing_if` where you want a field left out.
- **`omitempty` is a fixed rule; `skip_serializing_if` is a function.** Go leaves out every zero value: `false`, `0`, `""`, `nil`. Serde leaves out exactly what you say, so `emailVerified: false` is still written unless you ask otherwise.
- **Names match exactly.** Go's `Unmarshal` prefers an exact match but also accepts a case-insensitive one, so `"USERNAME"` fills `UserName`. Serde only accepts the exact name, plus any `alias` you add.
- **Missing fields are errors.** In Go, a missing field silently stays at its zero value, and telling "missing" from "zero" takes a pointer. In serde, a missing field is an error unless it's an `Option` or has a default.
- **Unknown fields.** `decoder.DisallowUnknownFields()` becomes `#[serde(deny_unknown_fields)]`, set on the type rather than on each decoder.
- **`map[string]any` becomes `serde_json::Value`.**
- **Errors.** Go's `*json.UnmarshalTypeError` gives a byte offset and a field name; serde_json gives a line and column.

## Further Reading

- [Serde](https://serde.rs/), the official guide, in particular [container attributes](https://serde.rs/container-attrs.html) and [field attributes](https://serde.rs/field-attrs.html)
- [serde_json](https://docs.rs/serde_json/latest/serde_json/) and [`serde_json::Value`](https://docs.rs/serde_json/latest/serde_json/enum.Value.html)
- [RFC 6901: JSON Pointer](https://www.rfc-editor.org/rfc/rfc6901)
