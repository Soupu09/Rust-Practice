fn main() {
    let mut count = 0;
    let mut increase = || {
        count += 1;
        println!("Count: {}", count);
    };
    increase();
    increase();
    increase();
}