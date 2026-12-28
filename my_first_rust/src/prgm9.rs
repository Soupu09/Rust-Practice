enum CertificateStatus {
    Valid,
    Expired,
    Untrusted,
}
fn main() {
    let status = CertificateStatus::Expired;
    match status {
        CertificateStatus::Valid => {
            println!("Certificate is valid");
        }
        CertificateStatus::Expired => {
            println!("Certificate has expired");
        }
        CertificateStatus::Untrusted => {
            println!("Certificate is not trusted");
        }
    }
}