# Hints for Enum Representations

## Hint 1: One Attribute per Shape
Externally tagged is serde's default and needs no attribute. `#[serde(tag = "type")]` makes an enum internally tagged, `#[serde(tag = "op", content = "data")]` adjacently tagged, and `#[serde(untagged)]` untagged. Line each type up with its examples in the README to see which it needs.

## Hint 2: Names `rename_all` Can't Produce
No case conversion turns `PaymentSucceeded` into `payment.succeeded`, so each event variant gets its own `#[serde(rename = "payment.succeeded")]`. The other enums only need a `rename_all`.

## Hint 3: The Fields Inside the Variants
On an enum, `rename_all` renames the variants, not the fields of struct variants. For those, there's `rename_all_fields`: `#[serde(tag = "type", rename_all_fields = "camelCase")]`.

## Hint 4: A Variant for Everything Else
`#[serde(other)]` on a unit variant makes it the one serde picks for any tag that doesn't match another variant. It works on internally and adjacently tagged enums, and only when reading, which is all `Event` needs: derive `Deserialize` for it, not `Serialize`.

## Hint 5: Untagged Means Trial and Error
An untagged enum tries its variants in the order they're declared and keeps the first that fits. A string can only fit `One` and an array only `Many`, so the order doesn't matter here, but it would if two variants could accept the same input. `to_vec` itself is a `match` on the two variants.
