[View the Scoreboard](SCOREBOARD.md)

# Challenge 18: Temperature Converter

## Problem Statement

Convert temperatures between Celsius and Fahrenheit, and round the results to a given number of decimal places.

Then model a temperature the way Rust code usually would: as an enum that carries its unit. A bare `f64` doesn't say whether `20.0` is a pleasant day or a cold one; `Temperature::Celsius(20.0)` does. Add kelvin while you're at it, and a check for temperatures below absolute zero.

## Function Signatures

```rust
pub fn celsius_to_fahrenheit(celsius: f64) -> f64
pub fn fahrenheit_to_celsius(fahrenheit: f64) -> f64
pub fn round_to(value: f64, decimals: u32) -> f64

pub enum Temperature {
    Celsius(f64),
    Fahrenheit(f64),
    Kelvin(f64),
}

impl Temperature {
    pub fn to_celsius(self) -> f64
    pub fn to_fahrenheit(self) -> f64
    pub fn to_kelvin(self) -> f64
    pub fn is_physical(self) -> bool
}

impl fmt::Display for Temperature
```

## Conversion Formulas

- **Celsius to Fahrenheit:** F = C × 9/5 + 32
- **Fahrenheit to Celsius:** C = (F − 32) × 5/9
- **Celsius to kelvin:** K = C + 273.15

## Requirements

1. `round_to` rounds to the given number of decimal places, with halfway cases away from zero (`12.5` becomes `13`, `-12.5` becomes `-13`), like `f64::round`.
2. `Temperature` converts to every unit, including its own (converting to the same unit returns the value unchanged).
3. `is_physical` is `false` for anything colder than absolute zero (0 K, −273.15 °C, −459.67 °F). Conversions can leave a tiny rounding error, so treat anything within `1e-9` kelvin of zero as zero.
4. `Display` prints the value with one decimal and the unit: `36.6 °C`, `98.6 °F`, `300.0 K`.

## Sample Input and Output

### Sample Input 1

```
celsius_to_fahrenheit(100.0)
```

### Sample Output 1

```
212.0
```

### Sample Input 2

```
round_to(12.345, 2)
```

### Sample Output 2

```
12.35
```

### Sample Input 3

```
Temperature::Kelvin(0.0).to_celsius()
```

### Sample Output 3

```
-273.15
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 18` from the repository root. It copies the starter code to `challenge-18/submissions/<your-username>/solution.rs`.
- **Implement** everything marked with `todo!()`.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-18/submissions/<your-username>
cargo test
```

Or from the `challenge-18/` directory:

```bash
./run_tests.sh <your-username>
```
