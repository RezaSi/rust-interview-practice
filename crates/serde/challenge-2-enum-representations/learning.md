# Learning Materials for Enum Representations

## Four Ways to Write an Enum

JSON has no sum types, so formats invent a convention for "one of these". Serde knows the four common ones. Here is one enum in each:

```rust
enum Shape {
    Circle { radius: f64 },
    Square { side: f64 },
}
```

| Representation | Attribute | `Shape::Circle { radius: 1.0 }` |
|----------------|-----------|---------------------------------|
| Externally tagged | none, it's the default | `{"Circle": {"radius": 1.0}}` |
| Internally tagged | `#[serde(tag = "kind")]` | `{"kind": "Circle", "radius": 1.0}` |
| Adjacently tagged | `#[serde(tag = "kind", content = "data")]` | `{"kind": "Circle", "data": {"radius": 1.0}}` |
| Untagged | `#[serde(untagged)]` | `{"radius": 1.0}` |

A unit variant, one without data, is written as just its name, `"Point"`, when externally tagged, as `{"kind": "Point"}` when internally or adjacently tagged, and as `null` when untagged.

Which one to use is usually not your choice: it's whatever the format you're reading uses. When it is your choice, the trade-offs below help.

## Externally Tagged

The default works for every kind of variant: unit, newtype (`Publish(String)`), tuple and struct. The tag comes first, so serde knows the variant before it reads the data and never has to buffer anything. It's common in formats designed by Rust programs, like configuration files, and less so in web APIs.

## Internally Tagged

The tag sits next to the variant's own fields. Most web APIs that send different kinds of objects do this: webhook events, the `kind` of a Kubernetes object, the `type` of a GitHub event.

It has limits. There has to be an object to put the tag into, so it works for struct variants, unit variants, and newtype variants that wrap a struct or a map. A tuple variant is rejected at compile time, and a newtype variant wrapping a string or a number fails at runtime, when serializing.

It also has a cost. The tag can come anywhere in the object, even last, so serde reads the whole object into a buffer before it knows which variant to build. That takes some time and memory, and errors found in the buffered data lose their position: you get `missing field `reason`` without a line and column.

## Adjacently Tagged

The tag and the content are two fields of one object, so every kind of variant works, including newtypes around strings. Message protocols use it a lot, under names like `type`/`payload` or `op`/`data`. A unit variant is written without the content field; when reading, a missing content field or `null` both work.

## Untagged

There's no tag at all. Serde tries the variants in the order they're declared and returns the first one that deserializes. That's the right tool when the shape itself tells the variants apart, like "one item or a list", or "a number or a string".

Two things to watch:

- **Order matters when shapes overlap.** In `enum Amount { Exact(u64), Approximate(f64) }`, `5` fits both, and the first variant listed wins.
- **Errors are vague.** When nothing fits, serde can't know which variant you meant, so all it can say is `data did not match any variant of untagged enum Recipients`. Untagged enums are also buffered, like internally tagged ones.

## Renaming Variants and Their Fields

- `rename_all` on an enum renames its variants: `#[serde(rename_all = "snake_case")]` turns `PaymentSucceeded` into `payment_succeeded`.
- `rename_all_fields` renames the fields inside struct variants, which `rename_all` on the enum doesn't touch.
- `rename` on a single variant gives it any name at all, such as `payment.succeeded`.

## Event Types You Don't Know Yet

Providers add event types all the time. If a new type makes deserialization fail, the webhook handler returns an error, the provider marks the delivery as failed and keeps retrying it, and every retry fails the same way. `#[serde(other)]` on a unit variant catches every tag that matches no other variant:

```rust
#[derive(Deserialize)]
#[serde(tag = "type")]
enum Event {
    #[serde(rename = "order.created")]
    OrderCreated { order_id: String },
    #[serde(other)]
    Unknown,
}
```

It works on internally and adjacently tagged enums, for reading only, and the unknown event's data is thrown away. When you need to keep it, for example to log or store it, wrap the enum in an untagged one with a fallback:

```rust
#[derive(Deserialize)]
#[serde(untagged)]
enum AnyEvent {
    Known(Event), // without the Unknown variant
    Other(serde_json::Value),
}
```

The catch is that a known event with a missing or broken field also ends up in `Other` instead of producing an error, so check what lands there.

## Coming from Go

Go has no sum types, so the usual way to read a webhook in Go decodes twice: once into an envelope to find the type, then again into the struct for that type.

```go
var envelope struct {
    Type string `json:"type"`
}
if err := json.Unmarshal(body, &envelope); err != nil {
    return err
}
switch envelope.Type {
case "payment.succeeded":
    var event PaymentSucceeded
    err = json.Unmarshal(body, &event)
    // ...
}
```

An internally tagged enum does both steps in one `from_str`, and from then on the compiler checks that every `match` on the event handles every variant, which a `switch` on a string can't do. The `default:` branch of the switch is what `#[serde(other)]` replaces.

"One item or a list" in Go takes a custom `UnmarshalJSON` method that tries one shape and then the other; an untagged enum is the same idea without the boilerplate. And where Go code would use an interface with a type switch for "one of several shapes", Rust uses an enum and `match`.

## Further Reading

- [Enum representations](https://serde.rs/enum-representations.html), in the serde guide
- [Container attributes](https://serde.rs/container-attrs.html) (`tag`, `content`, `untagged`, `rename_all_fields`) and [variant attributes](https://serde.rs/variant-attrs.html) (`rename`, `other`)
