fn main() {
    let scores = vec![40, 60, 75, 90, 55];
    let result: Vec<&i32> = scores.iter()
        .filter(|score| **score > 70)
        .collect();
    println!("{:?}", result);
}