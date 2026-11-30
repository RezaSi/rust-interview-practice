/// An employee record.
#[derive(Debug, Clone, PartialEq)]
pub struct Employee {
    pub id: u32,
    pub name: String,
    pub age: u32,
    pub salary: f64,
}

/// Keeps track of a list of employees.
#[derive(Debug, Default)]
pub struct Manager {
    employees: Vec<Employee>,
}

impl Manager {
    /// Creates a manager with no employees.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns all employees in the order they were added.
    pub fn employees(&self) -> &[Employee] {
        todo!("return the {} employees", self.employees.len())
    }

    /// Adds an employee to the end of the list.
    pub fn add_employee(&mut self, employee: Employee) {
        todo!("add {employee:?}")
    }

    /// Removes the first employee with the given id and returns it.
    pub fn remove_employee(&mut self, id: u32) -> Option<Employee> {
        todo!("remove the employee with id {id}")
    }

    /// Returns the average salary, or `None` when there are no employees.
    pub fn average_salary(&self) -> Option<f64> {
        todo!("average the salaries of {} employees", self.employees.len())
    }

    /// Returns the first employee with the given id.
    pub fn find_employee_by_id(&self, id: u32) -> Option<&Employee> {
        todo!("find the employee with id {id}")
    }

    /// Sets a new salary for the first employee with the given id.
    /// Returns `false` if there's no such employee.
    pub fn update_salary(&mut self, id: u32, salary: f64) -> bool {
        todo!("set the salary of employee {id} to {salary}")
    }
}
