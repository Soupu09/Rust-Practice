enum Employee {
    Developer(String),
    Tester(String),
    Manager(String),
}

fn main() {
    let employee = Employee::Tester(
        String::from("Souparnika")
    );
    match employee {
        Employee::Developer(name) => {
            println!("Developer: {}", name);
        }
        Employee::Tester(name) => {
            println!("Tester: {}", name);
        }
        Employee::Manager(name) => {
            println!("Manager: {}", name);
        }
    }
}