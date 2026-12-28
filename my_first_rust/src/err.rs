fn main() {
    let assets = vec!["cloudflare.com", "google.com", "isc.org"];

    let result = assets.get(1);

    match result {
        Some(asset) => println!("Asset found: {}", asset),
        None => println!("Asset not found"),
    }
}