fn main() {
    let name = String::from("Rust");

    let display = || {
        println!("{}", name);
    };

    display();
    display();
}