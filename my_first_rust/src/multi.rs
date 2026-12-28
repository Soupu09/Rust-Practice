fn main() {
    let day = 6;

    match day {
        1 | 2 | 3 | 4 | 5 => println!("Working day"),
        6 | 7 => println!("Weekend"),
        _ => println!("Invalid day"),
    }
}