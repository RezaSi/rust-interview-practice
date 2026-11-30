# Hints for Temperature Converter

## Hint 1: Float Literals
Write the constants as floats: `9.0 / 5.0`, not `9 / 5`. Rust won't mix integers and floats in one expression, and an integer `9 / 5` would be `1` anyway.

## Hint 2: Rounding to N Places
`f64::round` rounds to the nearest whole number. Scale up, round, scale down: multiply by 10 to the power of `decimals`, round, divide by the same factor. `10f64.powi(n)` takes an `i32`, so convert `decimals` with `as i32`.

## Hint 3: Matching on the Enum
Each conversion is a `match` on `self`. Every variant carries its value, so the pattern binds it: `Temperature::Celsius(c) => ...`.

## Hint 4: Convert Through One Unit
You don't need a formula for every pair. Convert everything to Celsius first (`to_celsius`), and write `to_fahrenheit` and `to_kelvin` in terms of it. A catch-all arm (`other => ...`) handles every variant you haven't matched explicitly.

## Hint 5: Display
`write!(f, "{value:.1} °C")` prints one decimal place. Match on `self` to pick the unit suffix.
