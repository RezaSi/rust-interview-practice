# Hints for Sum of Two Numbers

## Hint 1: The Last Expression Is the Return Value
A Rust function returns the value of its last expression, as long as that expression doesn't end with a semicolon. You don't need the `return` keyword for the simple case.

## Hint 2: `sum` Is One Operator
`a + b` already has the type `i32`, which is exactly what `sum` has to return.

## Hint 3: Don't Detect Overflow by Hand
You could compare against `i32::MAX` and `i32::MIN` yourself, but integer types already know how to do this. Look for methods on `i32` whose names start with `checked_`.

## Hint 4: One-Line Solutions
```rust
pub fn sum(a: i32, b: i32) -> i32 {
    a + b
}

pub fn checked_sum(a: i32, b: i32) -> Option<i32> {
    a.checked_add(b)
}
```
