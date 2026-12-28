struct Asset<'a> {
    name: &'a str,
}
fn main() {
    let website = String::from("cloudflare.com");
    let asset = Asset {
        name: &website,
    };
    println!("Asset: {}", asset.name);
}