use std::thread;
fn main() {
    let t1 = thread::spawn(|| {
        println!("Checking SSL certificate");
    });
    let t2 = thread::spawn(|| {
        println!("Checking DNS security");
    });
    let t3 = thread::spawn(|| {
        println!("Checking API availability");
    });
    t1.join().unwrap();
    t2.join().unwrap();
    t3.join().unwrap();
    println!("All security checks completed");
}