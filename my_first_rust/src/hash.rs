use std::collections::HashMap;

fn main() {
    let mut assets = HashMap::new();

    assets.insert("Cloudflare", "Safe");
    assets.insert("Google", "Safe");

    match assets.get("Cloudflare") {
        Some(status) => println!("Status: {}", status),
        None => println!("Asset not found"),
    }
}