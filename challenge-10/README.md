[View the Scoreboard](SCOREBOARD.md)

# Challenge 10: Polymorphic Shape Calculator

## Problem Statement

Model geometric shapes with a trait and write functions that work on any shape: the total area of a collection, the largest shape, and the shapes sorted by area.

In Go this is an exercise in interfaces. In Rust it's about traits and trait objects: `Box<dyn Shape>` lets one `Vec` hold rectangles, circles and triangles together, and `&dyn Shape` lets you hand them around without copying. Constructors validate their input, and because the fields are private, an invalid shape can't be built any other way.

## Types and Function Signatures

```rust
pub enum ShapeError {
    InvalidDimension { name: &'static str, value: f64 },
    NotATriangle { a: f64, b: f64, c: f64 },
}

pub trait Shape: fmt::Display {
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;
}

pub struct Rectangle { /* width, height */ }
pub struct Circle { /* radius */ }
pub struct Triangle { /* a, b, c */ }

impl Rectangle { pub fn new(width: f64, height: f64) -> Result<Self, ShapeError> }
impl Circle { pub fn new(radius: f64) -> Result<Self, ShapeError> }
impl Triangle { pub fn new(a: f64, b: f64, c: f64) -> Result<Self, ShapeError> }
// width(), height(), radius() and sides() getters are provided

pub enum SortOrder { Ascending, Descending }

pub fn describe(shape: &dyn Shape) -> String
pub fn total_area(shapes: &[Box<dyn Shape>]) -> f64
pub fn largest(shapes: &[Box<dyn Shape>]) -> Option<&dyn Shape>
pub fn sorted_by_area(shapes: &[Box<dyn Shape>], order: SortOrder) -> Vec<&dyn Shape>
```

The Go version has a `ShapeCalculator` struct with no fields. Rust doesn't need an object to hang functions on, so the calculator is just functions.

## Requirements

1. **Validation:** every length must be a positive, finite number: not zero, negative, `NaN` or infinite. The first invalid one is reported as `InvalidDimension` with its name (`"width"`, `"height"`, `"radius"`, `"a"`, `"b"` or `"c"`) and value. A triangle's sides must also satisfy the triangle inequality strictly: each side shorter than the other two combined. Otherwise it's `NotATriangle`.
2. **Area and perimeter:** use `std::f64::consts::PI` for circles (the perimeter of a circle is its circumference) and Heron's formula for triangles: with `s = (a + b + c) / 2`, the area is `√(s(s − a)(s − b)(s − c))`.
3. **Display:** shapes print their dimensions with Rust's default float formatting (`5.0` prints as `5`, `2.5` as `2.5`):
   - `Rectangle 5 x 3`
   - `Circle with radius 4`
   - `Triangle with sides 3, 4, 5`
4. **`describe`** returns `"<shape>: area <area>, perimeter <perimeter>"` with two decimals, for example `Rectangle 5 x 3: area 15.00, perimeter 16.00`.
5. **`largest`** returns the shape with the biggest area, or `None` for an empty slice. If several shapes tie, return the first of them.
6. **`sorted_by_area`** returns references to the shapes, sorted by area in the requested order, without changing the input. Shapes with equal areas keep their original order in both directions.
7. **Errors** implement `Display` and `std::error::Error`:
   - `InvalidDimension { name: "width", value: -2.0 }`: `width must be a positive, finite number, got -2`
   - `NotATriangle { a: 1.0, b: 2.0, c: 3.0 }`: `sides 1, 2, 3 can't form a triangle`

## Sample Usage

```rust
let shapes: Vec<Box<dyn Shape>> = vec![
    Box::new(Rectangle::new(5.0, 3.0)?),
    Box::new(Circle::new(4.0)?),
    Box::new(Triangle::new(3.0, 4.0, 5.0)?),
];

total_area(&shapes);                                // 15 + 16π + 6 ≈ 71.27
largest(&shapes).map(|s| s.to_string());            // Some("Circle with radius 4")

for shape in sorted_by_area(&shapes, SortOrder::Ascending) {
    println!("{}", describe(shape));
}
// Triangle with sides 3, 4, 5: area 6.00, perimeter 12.00
// Rectangle 5 x 3: area 15.00, perimeter 16.00
// Circle with radius 4: area 50.27, perimeter 25.13
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 10` from the repository root. It copies the starter code to `challenge-10/submissions/<your-username>/solution.rs`.
- **Implement** everything marked with `todo!()`.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-10/submissions/<your-username>
cargo test
```

Or from the `challenge-10/` directory:

```bash
./run_tests.sh <your-username>
```
