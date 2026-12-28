async fn check_website() {
    println!("Checking website");
}

fn main() {
    let future = check_website();

    println!("Future created");

    drop(future);
}