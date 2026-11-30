# Learning Materials for Employee Data Management

## Structs and `impl` Blocks

A struct groups related data. Methods live in a separate `impl` block:

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn origin() -> Self {           // no `self`: an associated function, called as Point::origin()
        Point { x: 0.0, y: 0.0 }
    }

    pub fn length(&self) -> f64 {       // reads the point
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn scale(&mut self, k: f64) {   // changes the point
        self.x *= k;
        self.y *= k;
    }

    pub fn into_tuple(self) -> (f64, f64) { // consumes the point
        (self.x, self.y)
    }
}
```

The first parameter says what the method needs: `&self` to read, `&mut self` to modify, `self` to take ownership. The compiler holds you to it: you can't call `scale` on a point you only have a shared reference to.

Fields are private to the module unless marked `pub`. `Manager` keeps its `Vec` private so callers can only change it through the methods, which is how it guarantees the rules in the README.

## Ownership When Adding and Removing

`add_employee(&mut self, employee: Employee)` takes the employee *by value*. After the call the caller no longer has it:

```rust
let alice = Employee { id: 1, name: "Alice".into(), age: 30, salary: 70_000.0 };
manager.add_employee(alice);
// println!("{}", alice.name); // error[E0382]: borrow of moved value: `alice`
```

That's not a limitation to work around with `.clone()`. It means the `Manager` is now the single owner of that data, and nobody else can change it behind its back.

Removing works the other way round. `Vec::remove` takes the element out of the vector and gives you ownership of it, which is why `remove_employee` can return `Option<Employee>` without cloning.

## Working with `Vec`

The methods you'll use most here:

```rust
let mut v = vec![10, 20, 30, 40];

v.push(50);                                     // append
let i = v.iter().position(|&x| x == 30);        // Some(2): index of the first match
let removed = v.remove(1);                      // 20, and v is [10, 30, 40, 50]
let last = v.swap_remove(0);                    // 10, the last element fills the gap: [50, 30, 40]
v.retain(|&x| x != 30);                         // remove every match: [50, 40]
```

`remove` keeps the order and costs O(n) because it shifts everything after the index. `swap_remove` is O(1) but changes the order. Pick based on what the data structure promises.

## Borrowing Instead of Copying

`find_employee_by_id` returns `Option<&Employee>`: a reference into the manager's vector, not a copy. The reference is tied to the borrow of `self`, and while it exists the manager can't be modified:

```rust
let bob = manager.find_employee_by_id(2);
manager.remove_employee(2);
// error[E0502]: cannot borrow `manager` as mutable because it is also borrowed as immutable
println!("{bob:?}");
```

This is the borrow checker preventing a real bug: removing an element shifts the vector, so the reference would point at a different employee, or at memory that was freed when the vector reallocated.

To change an element in place, borrow it mutably. `iter()` yields `&Employee`, `iter_mut()` yields `&mut Employee`:

```rust
let mut points = vec![Point { x: 1.0, y: 2.0 }, Point { x: 3.0, y: 4.0 }];

if let Some(p) = points.iter_mut().find(|p| p.x > 2.0) {
    p.scale(2.0); // changes the point inside the vector
}
```

One more convenience: `&self.employees` is a `&Vec<Employee>`, and Rust converts it to `&[Employee]` where a slice is expected (deref coercion). Returning a slice instead of `&Vec` hides how the data is stored.

## `Option` and the `?` Operator

Inside a function that returns `Option`, the `?` operator returns `None` early when a value is missing:

```rust
fn first_salary_of(manager: &Manager, id: u32) -> Option<f64> {
    let employee = manager.find_employee_by_id(id)?; // returns None if not found
    Some(employee.salary)
}
```

`Option::map` transforms the value inside without unwrapping it: `manager.find_employee_by_id(id).map(|e| e.salary)`.

## Averages

Iterators can sum floats directly. The count is a `usize`, so it has to be converted:

```rust
let total: f64 = prices.iter().sum();
let average = total / prices.len() as f64;
```

Dividing by zero with floats doesn't panic, it gives `NaN`. Handling the empty case explicitly and returning `None` is clearer for callers than a `NaN` or a made-up `0`.

## Derived Traits

`#[derive(...)]` asks the compiler to write common trait implementations:

- `Debug` for `{:?}` formatting, which you'll want on almost every type
- `Clone` for an explicit `.clone()` copy
- `PartialEq` for `==`, which the tests use to compare employees
- `Default` for a sensible empty value: `Manager::default()` is a manager with an empty `Vec`

## Coming from Go

If you solved this challenge in the Go track:

- **Receivers:** Go's `func (m *Manager) AddEmployee(...)` becomes `fn add_employee(&mut self, ...)`. Rust has no pointer-vs-value receiver decision; you choose between reading (`&self`), modifying (`&mut self`) and consuming (`self`).
- **Returning pointers into a slice:** Go's `FindEmployeeByID` returns `&m.Employees[i]`. If you later remove an employee, that pointer quietly refers to whichever employee slid into position `i`. Rust's `Option<&Employee>` can't outlive a modification of the vector; the compiler rejects the program instead.
- **Zero values:** `Manager{}` works in Go because a nil slice is usable. In Rust, `Manager::new()` or `Manager::default()` builds the empty value explicitly.
- **Missing results:** where Go returns `nil` or `0`, Rust returns `Option`. `average_salary` returning `None` for an empty list is information Go's `0` loses.
- **Removing from a slice:** Go's `append(s[:i], s[i+1:]...)` is `v.remove(i)`, and Go 1.21's `slices.DeleteFunc` is `v.retain(...)` with the condition inverted.

## Further Reading

- [The Rust Book: Using Structs to Structure Related Data](https://doc.rust-lang.org/book/ch05-00-structs.html)
- [The Rust Book: What Is Ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
- [The Rust Book: Storing Lists of Values with Vectors](https://doc.rust-lang.org/book/ch08-01-vectors.html)
- [`Vec` in the standard library docs](https://doc.rust-lang.org/std/vec/struct.Vec.html)
- [Rust by Example: Derive](https://doc.rust-lang.org/rust-by-example/trait/derive.html)
