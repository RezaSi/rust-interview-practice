# Learning Materials for Temperature Converter

## Floating-Point Numbers

Rust has two float types, `f32` and `f64`. Literals with a decimal point are `f64` unless the context says otherwise. Rust never converts between integers and floats implicitly:

```rust
let c = 25.0;            // f64
let f = c * 9.0 / 5.0 + 32.0;
// let bad = c * 9 / 5;  // error[E0277]: cannot multiply `{float}` by `{integer}`
let n: i32 = 7;
let x = n as f64 / 2.0;  // explicit conversion: 3.5
```

Floats can't represent most decimal fractions exactly. `0.1 + 0.2` is `0.30000000000000004`, and converting 37 °C to Fahrenheit gives `98.60000000000001`. That's why the tests compare with a tolerance, and why `round_to` exists.

## Rounding

`f64` has several rounding methods:

| Method | `2.5` | `-2.5` | `2.7` |
|--------|-------|--------|-------|
| `round` | `3.0` | `-3.0` | `3.0` |
| `round_ties_even` | `2.0` | `-2.0` | `3.0` |
| `floor` | `2.0` | `-3.0` | `2.0` |
| `ceil` | `3.0` | `-2.0` | `3.0` |
| `trunc` | `2.0` | `-2.0` | `2.0` |

Rounding to decimal places is "scale, round, unscale": `(x * 100.0).round() / 100.0`. If you only need rounding for *display*, format with a precision instead: `format!("{x:.2}")` gives a string without changing the number.

## Enums That Carry Data

A Rust enum variant can hold data, which makes an enum a good fit for "one value, several possible units":

```rust
enum Length {
    Meters(f64),
    Feet(f64),
}

impl Length {
    fn to_meters(self) -> f64 {
        match self {
            Length::Meters(m) => m,
            Length::Feet(ft) => ft * 0.3048,
        }
    }
}
```

`match` has to cover every variant, so adding `Length::Miles` later makes the compiler point at every conversion that needs updating. Converting through one central unit keeps the number of formulas small: two per unit instead of one per pair.

Types like `Temperature` are small and `Copy`, so methods take `self` by value. There's nothing to gain from borrowing an `f64`.

## Displaying Values

`Display` decides how a type looks with `{}` and what `to_string()` returns:

```rust
impl fmt::Display for Length {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Length::Meters(m) => write!(f, "{m:.2} m"),
            Length::Feet(ft) => write!(f, "{ft:.2} ft"),
        }
    }
}
```

`{:.1}` means one digit after the decimal point. Other useful format options: `{:>8}` right-aligns in 8 columns, `{:+}` always prints the sign, `{:e}` uses scientific notation.

## Coming from Go

If you solved this challenge in the Go track:

- **Rounding:** Go's `math.Round` rounds halfway cases away from zero, exactly like Rust's `f64::round`, so `Round(12.345, 2)` gives `12.35` in both.
- **Constants:** in Go, `9 / 5` in an untyped constant expression is integer division. The Rust compiler won't let you mix types, so the mistake is a compile error instead.
- **Units:** Go code often uses a named type per unit (`type Celsius float64`), and the type system then stops you from passing a `Fahrenheit` where a `Celsius` is expected. Rust can do the same with newtypes (`struct Celsius(f64)`); an enum is the better fit when the unit is only known at runtime.
- **Stringer:** Go's `String() string` method is Rust's `Display` trait.

## Further Reading

- [The Rust Book: Defining an Enum](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html)
- [The Rust Book: The `match` Control Flow Construct](https://doc.rust-lang.org/book/ch06-02-match.html)
- [`f64` in the standard library docs](https://doc.rust-lang.org/std/primitive.f64.html)
- [`std::fmt` formatting syntax](https://doc.rust-lang.org/std/fmt/index.html#syntax)
