trait Animal {
    fn make_sound(&self);
}
struct Dog;
impl Animal for Dog {
    fn make_sound(&self) {
        println!("Dog barks");
    }
}
fn main() {
    let dog = Dog;
    dog.make_sound();
}