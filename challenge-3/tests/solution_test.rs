use challenge_3::{Employee, Manager};

fn employee(id: u32, name: &str, age: u32, salary: f64) -> Employee {
    Employee {
        id,
        name: name.to_string(),
        age,
        salary,
    }
}

fn assert_average(manager: &Manager, expected: f64) {
    let average = manager
        .average_salary()
        .expect("expected an average salary, got None");
    assert!(
        (average - expected).abs() < 1e-6,
        "expected an average of {expected}, got {average}"
    );
}

fn names(manager: &Manager) -> Vec<&str> {
    manager
        .employees()
        .iter()
        .map(|e| e.name.as_str())
        .collect()
}

#[test]
fn new_manager_has_no_employees() {
    assert!(Manager::new().employees().is_empty());
}

#[test]
fn add_employee_appends_in_order() {
    let mut manager = Manager::new();
    manager.add_employee(employee(1, "Alice", 30, 70_000.0));
    manager.add_employee(employee(2, "Bob", 25, 65_000.0));

    assert_eq!(names(&manager), ["Alice", "Bob"]);
    assert_eq!(manager.employees()[0], employee(1, "Alice", 30, 70_000.0));
}

#[test]
fn duplicate_ids_are_allowed() {
    let mut manager = Manager::new();
    manager.add_employee(employee(1, "Alice", 30, 70_000.0));
    manager.add_employee(employee(2, "Bob", 25, 65_000.0));
    manager.add_employee(employee(1, "Derek", 40, 80_000.0));

    assert_eq!(manager.employees().len(), 3);
}

#[test]
fn remove_returns_the_removed_employee() {
    let mut manager = Manager::new();
    manager.add_employee(employee(1, "Alice", 30, 70_000.0));
    manager.add_employee(employee(2, "Bob", 25, 65_000.0));

    let removed = manager.remove_employee(1);

    assert_eq!(removed, Some(employee(1, "Alice", 30, 70_000.0)));
    assert_eq!(names(&manager), ["Bob"]);
}

#[test]
fn remove_keeps_the_order_of_the_others() {
    let mut manager = Manager::new();
    for (id, name) in [(1, "Alice"), (2, "Bob"), (3, "Charlie"), (4, "David")] {
        manager.add_employee(employee(id, name, 30, 50_000.0));
    }

    manager.remove_employee(2);

    assert_eq!(names(&manager), ["Alice", "Charlie", "David"]);
}

#[test]
fn remove_unknown_id_changes_nothing() {
    let mut manager = Manager::new();
    manager.add_employee(employee(1, "Alice", 30, 70_000.0));

    assert_eq!(manager.remove_employee(999), None);
    assert_eq!(names(&manager), ["Alice"]);
}

#[test]
fn remove_with_duplicate_ids_removes_the_first_only() {
    let mut manager = Manager::new();
    manager.add_employee(employee(1, "Alice", 30, 70_000.0));
    manager.add_employee(employee(1, "Derek", 40, 80_000.0));

    let removed = manager.remove_employee(1).map(|e| e.name);

    assert_eq!(removed.as_deref(), Some("Alice"));
    assert_eq!(names(&manager), ["Derek"]);
}

#[test]
fn average_salary() {
    let mut manager = Manager::new();
    manager.add_employee(employee(2, "Bob", 25, 65_000.0));
    manager.add_employee(employee(3, "Charlie", 35, 75_000.0));
    manager.add_employee(employee(4, "David", 45, 100_001.0));

    assert_average(&manager, 240_001.0 / 3.0);
}

#[test]
fn average_salary_with_no_employees_is_none() {
    let mut manager = Manager::new();
    assert_eq!(manager.average_salary(), None);

    manager.add_employee(employee(1, "Alice", 30, 70_000.0));
    manager.remove_employee(1);
    assert_eq!(manager.average_salary(), None);
}

#[test]
fn find_employee_by_id() {
    let mut manager = Manager::new();
    manager.add_employee(employee(2, "Bob", 25, 65_000.0));
    manager.add_employee(employee(3, "Charlie", 35, 75_000.0));

    let found = manager.find_employee_by_id(3);

    assert_eq!(found, Some(&employee(3, "Charlie", 35, 75_000.0)));
}

#[test]
fn find_unknown_id_returns_none() {
    let mut manager = Manager::new();
    manager.add_employee(employee(2, "Bob", 25, 65_000.0));

    assert_eq!(manager.find_employee_by_id(999), None);
}

#[test]
fn find_after_removal_returns_none() {
    let mut manager = Manager::new();
    manager.add_employee(employee(4, "David", 45, 100_000.0));
    manager.add_employee(employee(5, "Eva", 29, 95_000.0));

    manager.remove_employee(4);

    assert_eq!(manager.find_employee_by_id(4), None);
    assert_eq!(
        manager.find_employee_by_id(5).map(|e| e.name.as_str()),
        Some("Eva")
    );
}

#[test]
fn update_salary_changes_only_that_employee() {
    let mut manager = Manager::new();
    manager.add_employee(employee(1, "Alice", 30, 70_000.0));
    manager.add_employee(employee(2, "Bob", 25, 65_000.0));

    assert!(manager.update_salary(2, 72_500.0));

    assert_eq!(
        manager.find_employee_by_id(2).map(|e| e.salary),
        Some(72_500.0)
    );
    assert_eq!(
        manager.find_employee_by_id(1).map(|e| e.salary),
        Some(70_000.0)
    );
    assert_average(&manager, 71_250.0);
}

#[test]
fn update_salary_for_unknown_id_returns_false() {
    let mut manager = Manager::new();
    manager.add_employee(employee(1, "Alice", 30, 70_000.0));

    assert!(!manager.update_salary(7, 1.0));
    assert_eq!(
        manager.find_employee_by_id(1).map(|e| e.salary),
        Some(70_000.0)
    );
}
