fn main() {
    let risk_score = 85;

    let check_risk = || {
        if risk_score > 70 {
            println!("High risk detected");
        } else {
            println!("Low risk");
        }
    };
    check_risk();
}