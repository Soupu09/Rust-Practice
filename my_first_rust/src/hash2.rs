use std::collections::HashMap;

fn main() {
    let mut assets = HashMap::new();

    assets.insert("Cloudflare", "Safe");
    assets.insert("Google", "Safe");
    assets.insert("Example", "Vulnerable");

    for (name, status) in &assets {
        println!("{} : {}", name, status);
    }
}