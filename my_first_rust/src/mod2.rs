mod greeting {
    pub fn say_hello() {
        println!("Hello from Rust module!");
    }
}
fn main() {
    greeting::say_hello();
}