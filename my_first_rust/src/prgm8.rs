fn main() {
    let age: Option<i32> = None;
    match age {
        Some(value) => {
            println!("Age: {}", value);
        }
        None => {
            println!("Age not available");
        }
    }
}