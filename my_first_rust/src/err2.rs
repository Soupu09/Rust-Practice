fn divide(a: i32, b: i32) -> Result<i32, String> {

    if b == 0 {
        return Err(String::from("Cannot divide by zero"));
    }

    Ok(a / b)
}

fn main() {

    match divide(10, 2) {
        Ok(result) => println!("Result: {}", result),
        Err(error) => println!("Error: {}", error),
    }
}