use std::thread;
fn main() {
    let handle = thread::spawn(|| {
        println!("Security scan running in worker thread");
    });
    println!("Main thread running");
    handle.join().unwrap();
    println!("Scan completed");
}