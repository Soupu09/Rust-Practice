
fn main() {

    let certificates = vec![
        ("google.com", 90),
        ("example.com", 10),
        ("cloudflare.com", 80),
    ];

    let validate = |score: i32| {
        score >= 70
    };

    for (domain, score) in &certificates {

        if validate(*score) {
            println!("{}: PASS", domain);
        } else {
            println!("{}: FAIL", domain);
        }
    }
}
