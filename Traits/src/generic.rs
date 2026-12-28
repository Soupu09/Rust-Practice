fn display_value<T: std::fmt::Debug>(value: T) {
    println!("{:?}", value);
}

fn main() {
    display_value(100);
    display_value("Hello Rust");
    display_value(true);
}