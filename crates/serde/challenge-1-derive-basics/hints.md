# Hints for Derive Basics

## Hint 1: Derives First
Add `use serde::{Deserialize, Serialize};` and put `Serialize, Deserialize` in the `#[derive(...)]` of every type that goes to or from JSON, the two enums included. After that, each function is a single call to serde_json: `from_str`, `to_string` or `to_string_pretty`.

## Hint 2: Names
`#[serde(rename_all = "camelCase")]` on a struct renames all its fields; on an enum, `#[serde(rename_all = "lowercase")]` renames all its variants. One field can get a name of its own with `#[serde(rename = "type")]`.

## Hint 3: Missing Fields
A missing `Option` field is `None` without being told. For other types, `#[serde(default)]` on the field fills it with the type's `Default`: `false`, an empty `Vec`. Written on the struct instead, `#[serde(default)]` fills every missing field from the struct's own `Default` impl, which is what `Settings` needs: a missing `fontSize` should be 14, not 0.

## Hint 4: Leaving Out `None`
`#[serde(skip_serializing_if = "Option::is_none")]` leaves a field out of the output when the function named in the string returns `true` for it. Any function that takes `&T` and returns `bool` works, such as `Vec::is_empty`.

## Hint 5: Lenient or Strict
Serde ignores unknown keys unless the struct says `#[serde(deny_unknown_fields)]`. Several container attributes can share one `#[serde(...)]`, separated by commas.

## Hint 6: JSON of Any Shape
`serde_json::Value` holds any JSON document, and `Value::pointer` follows a JSON Pointer, escapes included. `to_string()` on a `Value` gives compact JSON, which for a string includes the quotes, so handle `Value::String` separately.
