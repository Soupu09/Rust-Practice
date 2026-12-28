#[derive(Debug)]
enum Status {
    Active,
    Inactive,
    OnLeave,
}

fn main() {
    let status = Status::OnLeave;
    match status {
        Status::Active => println!("Employee is working"),
        Status::Inactive => println!("Employee is inactive"),
        Status::OnLeave => println!("Employee is on leave"),
    }
}