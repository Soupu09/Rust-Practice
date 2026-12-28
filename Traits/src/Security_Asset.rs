
trait SecurityScan {
    fn scan(&self);
}

struct Certificate;
struct Network;
struct CryptoKey;

impl SecurityScan for Certificate {
    fn scan(&self) {
        println!("Checking certificate validity...");
    }
}

impl SecurityScan for Network {
    fn scan(&self) {
        println!("Checking network security...");
    }
}

impl SecurityScan for CryptoKey {
    fn scan(&self) {
        println!("Checking cryptographic key strength...");
    }
}

fn main() {
    let certificate = Certificate;
    let network = Network;
    let key = CryptoKey;

    certificate.scan();
    network.scan();
    key.scan();
}