fn main() {
    let numbers = vec![10, 20, 30, 40];
    let total: i32 = numbers.iter().sum();
    let count = numbers.iter().count();
    println!("Total: {}", total);
    println!("Count: {}", count);
}