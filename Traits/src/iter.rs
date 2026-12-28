fn main() {
    let assets = vec!["Website", "API", "Database"];
    for asset in assets.iter() {
        println!("{}", asset);
    }
    println!("Original collection: {:?}", assets);
}