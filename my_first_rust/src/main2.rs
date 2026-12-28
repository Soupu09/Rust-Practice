mod asset;
mod scoring;
mod report;
fn main() {
    println!("Security Assessment Application");
    println!("-------------------------------");
    asset::discover_assets();
    scoring::calculate_score();
    report::generate_report();
}
