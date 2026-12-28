fn main() {
    let mut name = String::from("Hello");
    let ref1 = &mut name;
    ref1.push_str(" Rust");
    println!("{}", ref1);

}