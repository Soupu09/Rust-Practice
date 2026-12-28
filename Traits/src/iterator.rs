fn main() {
    let assets = vec![
        ("Website", 30),
        ("API", 85),
        ("Database", 70),
        ("Server", 45),
        ("Private Key", 95),
    ];
    let high_risk: Vec<(&str, u32)> = assets
        .iter()
        .filter(|asset| asset.1 > 60)
        .copied()
        .collect();
    println!("High Risk Assets:");
    for (name, score) in &high_risk {
        println!("{} - {}%", name, score);
    }
    println!("Total high-risk assets: {}", high_risk.len());
}
