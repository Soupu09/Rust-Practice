fn main() {
    let name = String::from("Rust");
    let display = move || {
        println!("{}", name);
    };
    display();
}