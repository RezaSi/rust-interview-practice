# Learning Materials for Polymorphic Shape Calculator

## Traits

A trait describes behavior that several types can share:

```rust
pub trait Shape: fmt::Display {
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;
}

impl Shape for Rectangle {
    fn area(&self) -> f64 { self.width * self.height }
    fn perimeter(&self) -> f64 { 2.0 * (self.width + self.height) }
}
```

`Shape: fmt::Display` makes `Display` a *supertrait*: a type can only implement `Shape` if it also implements `Display`, and anything that has a `Shape` can be printed with `{}`. It plays the role of embedding `fmt.Stringer` in a Go interface.

Traits can also provide default method bodies that implementors may override, and they can be implemented for types you didn't write, as long as either the trait or the type belongs to your crate.

## Static and Dynamic Dispatch

There are two ways to write a function that works with "any shape":

```rust
// Generic: one copy of the function per concrete type, calls resolved at compile time.
fn total_area_of<S: Shape>(shapes: &[S]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

// Trait object: one copy of the function, calls go through a vtable at runtime.
fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}
```

The generic version is faster and is the usual default, but every element of `&[S]` has the same type `S`: a slice of only rectangles, or only circles. To mix shapes in one collection you need trait objects. `dyn Shape` has no fixed size (a circle and a triangle take different amounts of memory), so it always lives behind a pointer: `Box<dyn Shape>` when you own it, `&dyn Shape` when you borrow it.

Not every trait can be used as `dyn Trait`. A method with a generic type parameter, or one that returns `Self`, can't be called through a vtable. The compiler tells you when that happens.

## Traits or an Enum?

The same model could be written as an enum:

```rust
enum Shape {
    Rectangle { width: f64, height: f64 },
    Circle { radius: f64 },
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Rectangle { width, height } => width * height,
            Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
        }
    }
}
```

An enum is a closed set: easy to add a new *operation* (another `match`), hard to add a new *variant* (every `match` has to change). A trait is open: anyone can add a new shape, as the tests do with their own `Square`, but adding a method means updating every implementation. Pick the one whose axis of change matches your problem.

## Constructors That Validate

Rust has no constructors in the language; `new` is a convention. Returning `Result<Self, E>` from it, and keeping the fields private, guarantees that every `Rectangle` in the program has passed validation:

```rust
pub struct Rectangle {
    width: f64,   // private: can't be set from outside this module
    height: f64,
}

impl Rectangle {
    pub fn new(width: f64, height: f64) -> Result<Self, ShapeError> {
        // check, then build
    }
}
```

Once that's true, `area` and `perimeter` never have to worry about negative sides.

## Floats Are Awkward

`f64` follows IEEE 754, which brings a few surprises:

- `NaN` isn't equal to anything, itself included, and every comparison with it is `false`. A check like `if x <= 0.0 { reject }` lets `NaN` through. Accept what you want instead of rejecting what you don't: `if x.is_finite() && x > 0.0 { accept }`.
- Because of `NaN`, `f64` implements `PartialOrd` but not `Ord`, so `sort()` and `max()` don't work on floats. Use `sort_by` with `f64::total_cmp`, which defines an order for every value including `NaN`.
- Test floats with a tolerance. `0.1 + 0.2 == 0.3` is false.
- Formatting: `{}` prints the shortest representation that round-trips (`5.0` becomes `5`), `{:.2}` rounds to two decimals.

## Stable Sorting

A sort is *stable* if equal elements keep their relative order. `slice::sort_by` is stable; `sort_unstable_by` isn't, and is a bit faster. Stability is also why `sort_by` followed by `reverse()` isn't the same as sorting descending: reversing flips the order of equal elements too.

## Coming from Go

If you solved this challenge in the Go track:

- **Implicit vs explicit:** a Go type satisfies `Shape` just by having the methods. In Rust you write `impl Shape for Rectangle`, and the compiler checks the implementation against the trait at that spot.
- **Stringer:** embedding `fmt.Stringer` in the interface corresponds to the `fmt::Display` supertrait. Implement `Display`, and `to_string()` comes for free.
- **Errors from constructors:** Go's `NewRectangle` returns `(*Rectangle, error)`, and the pointer is `nil` on error. Rust returns `Result<Rectangle, ShapeError>`, and there's no rectangle to misuse when it fails.
- **Sorting:** Go's `sort.Slice` isn't stable; you need `sort.SliceStable` for this challenge's tie rule. Rust's `sort_by` is stable by default.
- **NaN:** Go has the same IEEE rules; `math.IsNaN(x)` is `x.is_nan()`.
- **Calculator struct:** an empty struct whose methods take no state is how Go groups functions. Rust has modules for that, so the calculator is plain functions.

## Further Reading

- [The Rust Book: Traits: Defining Shared Behavior](https://doc.rust-lang.org/book/ch10-02-traits.html)
- [The Rust Book: Using Trait Objects That Allow for Values of Different Types](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)
- [`f64::total_cmp`](https://doc.rust-lang.org/std/primitive.f64.html#method.total_cmp)
- [`slice::sort_by`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by) (stable) and [`sort_unstable_by`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_unstable_by)
- [Rust by Example: Supertraits](https://doc.rust-lang.org/rust-by-example/trait/supertraits.html)
