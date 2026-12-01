# Hints for Real-World Payloads

## Hint 1: Two Names for One Field
`#[serde(rename = "ts", alias = "time")]` writes and reads `ts`, and also reads `time`. Aliases work on enum variants too, so `"warning"` can be another name for `Level::Warn`.

## Hint 2: Everything Else
`#[serde(flatten)]` on a `BTreeMap<String, Value>` field collects every key the struct doesn't name into that map. The known keys don't end up in it.

## Hint 3: Borrowing
Deriving `Deserialize` for a struct with a lifetime works like any other derive. A `&'a str` field borrows from the input without being told. A `Cow<'a, str>` field only borrows if you ask, with `#[serde(borrow)]`; otherwise serde always gives you an owned copy. Attributes combine: `#[serde(borrow, rename = "msg", alias = "message")]`.

## Hint 4: Reading Line by Line
`str::lines` splits on `\n` and also strips the `\r` of a `\r\n`. Number the lines before skipping blank ones, with `enumerate`, or the line numbers in the errors will be off. `error.to_string()` gives serde_json's message.

## Hint 5: Reading Only What You Need
Serde skips the keys a struct doesn't name, without checking what's in them. A small struct with just a `level: Level` field, declared inside `count_levels` if you like, reads the level from records that would fail as a full `LogRecord`.

## Hint 6: Keeping JSON as It Is
`serde_json::value::RawValue` holds a piece of JSON without parsing it into values: serde_json checks that it's valid and remembers the text. As a borrowed `&'a RawValue` field it needs `#[serde(borrow)]`, and `payload.get()` returns the original text.
