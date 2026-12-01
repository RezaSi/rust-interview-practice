# Learning Materials for Real-World Payloads

## Keys You Didn't Declare: `flatten`

`#[serde(flatten)]` on a map field collects every key the struct doesn't name:

```rust
#[derive(Deserialize)]
struct Event {
    id: u64,
    kind: String,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}
```

That's useful for logs and events, where the set of keys is open, and for proxies that have to pass on what they don't understand. Flatten also works the other way, pulling the fields of another struct up to the same level:

```rust
#[derive(Deserialize)]
struct Pagination {
    page: u32,
    per_page: u32,
}

#[derive(Deserialize)]
struct SearchQuery {
    text: String,
    #[serde(flatten)]
    pagination: Pagination, // reads {"text": "...", "page": 2, "per_page": 50}
}
```

Two caveats. A struct with a flattened field is read through a buffer, much like an internally tagged enum, which costs some speed. And flatten can't be combined with `deny_unknown_fields`.

## Old and New Names: `alias`

When a field is renamed, old data doesn't go away. `#[serde(rename = "ts", alias = "time")]` writes `ts` and reads either name, so readers accept both while writers move to the new one. Aliases work on enum variants too. A record with both names is an error, ``duplicate field `ts` ``, because both fill the same field.

## Borrowing Instead of Copying

Deserializing a `String` allocates and copies. For large inputs full of strings, that can be most of the work, and it isn't always needed: the text is already in memory. A struct with a lifetime can point into the input instead:

```rust
#[derive(Deserialize)]
struct Tag<'a> {
    name: &'a str,               // always borrowed
    #[serde(borrow)]
    label: Cow<'a, str>,         // borrowed when it can be, owned otherwise
}

let input = String::from(r#"{"name": "rust", "label": "Rust \u2764"}"#);
let tag: Tag = serde_json::from_str(&input)?;
// tag can't outlive input; the compiler checks that
```

A few rules decide when borrowing works:

- **Escapes.** A JSON string with escape sequences, like `\n` or `\u2764`, doesn't appear in the input as the text it stands for, so there's nothing to point at. A `&str` field fails with ``expected a borrowed string``; a `Cow` falls back to an owned copy.
- **`#[serde(borrow)]`.** Serde borrows into `&str` and `&[u8]` fields without being asked. For anything else, including `Cow<'a, str>` and `&'a RawValue`, it only borrows when the field says `#[serde(borrow)]`. Without it, a `Cow` is always `Owned`, and it's easy not to notice.
- **The source.** `from_str` and `from_slice` can lend out parts of the input. `from_reader` can't, because the data arrives in pieces that are thrown away as it reads. It requires `T: DeserializeOwned`, a type that borrows nothing, so a struct with borrowed fields doesn't compile with it; the error says the `Deserialize` implementation "is not general enough".

For small payloads, owned `String`s are simpler and the difference doesn't matter. Borrowing pays off when the input is large and many of its strings are kept or only looked at.

## Line-Delimited JSON

Logs and data exports are often JSON Lines, also called NDJSON: one JSON value per line. Reading them line by line keeps each record independent, so one broken line costs one record, and the line number goes into the error:

```rust
for (index, line) in input.lines().enumerate() {
    match serde_json::from_str::<Record>(line) {
        Ok(record) => handle(record),
        Err(error) => eprintln!("line {}: {error}", index + 1),
    }
}
```

When the values aren't separated by newlines, `serde_json::Deserializer::from_str(input).into_iter::<T>()` reads them one after another as an iterator. It can't recover from a syntax error, though: once a value is broken, it can't tell where the next one starts, so it stops there.

## Reading Only What You Need

Serde skips keys a struct doesn't name without building values for them and without checking their types; the JSON only has to be well-formed. A struct with one field is a cheap way to read one thing from large records, or from records that are broken in ways that don't matter to you:

```rust
#[derive(Deserialize)]
struct JustTheId {
    id: u64,
}
```

## Raw JSON: `RawValue`

`serde_json::value::RawValue`, behind serde_json's `raw_value` feature, is a piece of JSON that's been checked for syntax and kept as text. It's the tool for:

- **Signatures.** Webhook providers sign the exact bytes they send. Parsing and re-serializing changes spacing, key order and number formatting, and the signature no longer matches.
- **Passing data on.** A gateway can forward a payload without understanding it.
- **Deciding later.** Read the envelope first, then parse the payload into the type the envelope names:

```rust
let delivery: Delivery = serde_json::from_str(body)?;
if delivery.event == "order.created" {
    let order: Order = serde_json::from_str(delivery.payload.get())?;
    // ...
}
```

- **Numbers.** `12345678901234567890123` doesn't fit in a `u64` or an `f64`, and `10.50` reads back as `10.5`. Kept raw, both stay exactly as they were.

A borrowed `&'a RawValue` field needs `#[serde(borrow)]`; `Box<RawValue>` owns a copy and has no lifetime.

## Coming from Go

- **Raw JSON.** `json.RawMessage` is Go's `RawValue`. It's a copy of the bytes, where `&RawValue` can point into the input.
- **Unknown keys.** Go's `encoding/json` has no way to collect undeclared keys while decoding a struct. The usual approach decodes the same input twice, once into the struct and once into a `map[string]any`, then deletes the known keys from the map. `flatten` does it in one pass.
- **Renamed fields.** A struct tag holds one name, so accepting an old name in Go means a custom `UnmarshalJSON` or a second field. `alias` is one attribute.
- **Copying.** Decoding into a Go struct always copies strings out of the input. Rust can point into it, because the record's lifetime ties it to the input and the compiler makes sure the input lives long enough.
- **Reading line by line.** `bufio.Scanner` with `json.Unmarshal` on each line is the Go version of `lines()` with `from_str`. `bufio.Scanner` gives up on lines longer than 64 KiB by default, with `token too long`, unless you give it a bigger buffer; `str::lines` has no such limit.

## Further Reading

- [Deserializer lifetimes](https://serde.rs/lifetimes.html), on borrowing and `DeserializeOwned`
- [Struct flattening](https://serde.rs/attr-flatten.html)
- [`serde_json::value::RawValue`](https://docs.rs/serde_json/latest/serde_json/value/struct.RawValue.html) and [`serde_json::StreamDeserializer`](https://docs.rs/serde_json/latest/serde_json/struct.StreamDeserializer.html)
- [JSON Lines](https://jsonlines.org/)
