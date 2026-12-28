mod greeting {
    pub fn say_hello() {
        println!("Hello!");
    }
}
use greeting::say_hello;
fn main() {
    say_hello();
    say_hello();
}