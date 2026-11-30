[View the Scoreboard](SCOREBOARD.md)

# Challenge 3: Employee Data Management

## Problem Statement

You're managing a list of employees, each with an `id`, `name`, `age` and `salary`. Implement a `Manager` that can:

1. **add_employee**: add a new employee to the end of the list.
2. **remove_employee**: remove an employee by id and hand the removed record back.
3. **average_salary**: calculate the average salary of all employees.
4. **find_employee_by_id**: look up an employee by id without copying it.
5. **update_salary**: change one employee's salary in place.
6. **employees**: give read-only access to the whole list.

Most of this challenge is about ownership: who owns an `Employee` after you add it, what you get back when you remove one, and how to look at data inside the `Manager` without taking it out.

## Structures and Function Signatures

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Employee {
    pub id: u32,
    pub name: String,
    pub age: u32,
    pub salary: f64,
}

#[derive(Debug, Default)]
pub struct Manager {
    employees: Vec<Employee>,
}

impl Manager {
    pub fn new() -> Self
    pub fn employees(&self) -> &[Employee]
    pub fn add_employee(&mut self, employee: Employee)
    pub fn remove_employee(&mut self, id: u32) -> Option<Employee>
    pub fn average_salary(&self) -> Option<f64>
    pub fn find_employee_by_id(&self, id: u32) -> Option<&Employee>
    pub fn update_salary(&mut self, id: u32, salary: f64) -> bool
}
```

`new` is already written for you.

## Rules

- Employees keep the order they were added in. Removing one doesn't reorder the others.
- Ids don't have to be unique. When several employees share an id, `remove_employee`, `find_employee_by_id` and `update_salary` act on the first one that was added.
- `remove_employee` returns `None` if no employee has that id.
- `average_salary` returns `None` when there are no employees. (The Go version returns `0`, which you can't tell apart from a team of unpaid interns.)
- `update_salary` returns `true` if it found and updated the employee, `false` otherwise.

## Sample Usage

```rust
let mut manager = Manager::new();
manager.add_employee(Employee { id: 1, name: "Alice".to_string(), age: 30, salary: 70_000.0 });
manager.add_employee(Employee { id: 2, name: "Bob".to_string(), age: 25, salary: 65_000.0 });

let removed = manager.remove_employee(1);         // Some(Employee { id: 1, name: "Alice", .. })
let average = manager.average_salary();           // Some(65000.0)
let bob = manager.find_employee_by_id(2);         // Some(&Employee { id: 2, name: "Bob", .. })
let raised = manager.update_salary(2, 68_000.0);  // true
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 3` from the repository root. It copies the starter code to `challenge-3/submissions/<your-username>/solution.rs`.
- **Implement** the methods marked with `todo!()`.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-3/submissions/<your-username>
cargo test
```

Or from the `challenge-3/` directory:

```bash
./run_tests.sh <your-username>
```
