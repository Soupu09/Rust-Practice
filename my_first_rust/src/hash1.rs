use std::collections::HashMap;

fn main() {
    let mut assets = HashMap::new();

    assets.insert("Cloudflare", "Safe");
    assets.insert("Cloudflare", "Vulnerable");

    println!("{:?}", assets);
}