struct Point(i32, i32);

fn main() {

    let p1 = Point(10, 20);

    println!("X: {}", p1.0);
    println!("Y: {}", p1.1);
}