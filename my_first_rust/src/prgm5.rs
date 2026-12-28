#[derive(Debug)]
enum Status {
    Active,
    Inactive,
    OnLeave,
}

fn main() {
    let employee_status = Status::Active;

    println!("Employee status: {:?}", employee_status);
}