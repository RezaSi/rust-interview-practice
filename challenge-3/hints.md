# Hints for Employee Data Management

## Hint 1: Returning the List
`self.employees` is a `Vec<Employee>`, and `&self.employees` is a `&Vec<Employee>`. Rust converts that to the `&[Employee]` the signature asks for automatically, so the body of `employees` is a single expression.

## Hint 2: Adding Moves the Employee
`add_employee` takes `employee: Employee` by value, which means the caller hands over ownership. You don't need to clone it; `Vec::push` takes ownership too.

## Hint 3: Finding a Position
To remove something you first need its index. Iterators have a method that returns the index of the first element matching a condition, as an `Option<usize>`. Look at `Iterator::position`.

## Hint 4: Removing Without Reordering
`Vec::remove(index)` takes the element out, shifts the rest left to keep the order, and returns the removed value. (`swap_remove` is faster but moves the last element into the gap, which breaks the ordering rule.) `Option::map` lets you apply it only when an index was found.

## Hint 5: Averages and `None`
Handle the empty case first and return `None`. Otherwise sum the salaries with an iterator and divide by the number of employees. `len()` is a `usize`, so convert it with `as f64` before dividing.

## Hint 6: Borrowing for Lookups
`self.employees.iter()` yields `&Employee`, so `.find(...)` on it already gives you `Option<&Employee>`. For `update_salary` you need a mutable reference instead: use `iter_mut()`, which yields `&mut Employee`.

## Hint 7: Putting It Together
```rust
pub fn remove_employee(&mut self, id: u32) -> Option<Employee> {
    let index = self.employees.iter().position(|e| e.id == id)?;
    Some(self.employees.remove(index))
}

pub fn update_salary(&mut self, id: u32, salary: f64) -> bool {
    match self.employees.iter_mut().find(|e| e.id == id) {
        Some(employee) => {
            employee.salary = salary;
            true
        }
        None => false,
    }
}
```
