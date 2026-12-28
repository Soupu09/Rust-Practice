
trait SecurityScan {
    fn scan(&self);
}

struct Asset<T> {
    name: String,
    value: T,
}

impl<T: std::fmt::Display> Asset<T> {
    fn display(&self) {
        println!("Asset: {}", self.name);
        println!("Value: {}", self.value);
    }
}

struct Certificate;

impl SecurityScan for Certificate {
    fn scan(&self) {
        println!("Certificate scan completed!");
    }
}

fn main() {

    let asset1 = Asset {
        name: String::from("Certificate"),
        value: 90,
    };

    let asset2 = Asset {
        name: String::from("Domain"),
        value: "cloudflare.com",
    };

    asset1.display();
    asset2.display();

    let certificate = Certificate;
    certificate.scan();
}