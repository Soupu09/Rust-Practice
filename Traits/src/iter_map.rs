fn main() {
    let numbers = vec![1, 2, 3, 4];
    let result: Vec<i32> = numbers.iter()
        .map(|n| n * 2)
        .collect();
    println!("{:?}", result);
}