fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {

    if x.len() > y.len() {
        x
    } else {
        y
    }
}
fn main() {
    let first = "Rust";
    let second = "Programming";
    let result = longest(first, second);
    println!("Longest: {}", result);
}