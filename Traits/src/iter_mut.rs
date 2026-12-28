fn main() {
    let mut scores = vec![40, 60, 80];

    for score in scores.iter_mut() {
        *score += 10;
    }

    println!("{:?}", scores);
}