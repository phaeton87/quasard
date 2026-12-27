//! A paired LAN TV uses a self-signed certificate. Bind the first public key to
//! the already provisioned address and MAC, then require that key on every use.
//! Rustls verifies the CertificateVerify signature in both supported TLS versions.
use super::*;
use std::{net::Ipv4Addr, sync::OnceLock};
use tokio_rustls::{
    TlsConnector,
    rustls::{
        self, ClientConfig, DigitallySignedStruct, Error, SignatureScheme,
        client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
        pki_types::{CertificateDer, ServerName, UnixTime},
    },
};
#[derive(Debug)]
struct Paired {
    address: Ipv4Addr,
    expected: Option<[u8; 32]>,
    observed: OnceLock<[u8; 32]>,
    signatures: rustls::crypto::WebPkiSupportedAlgorithms,
}
impl ServerCertVerifier for Paired {
    fn verify_server_cert(
        &self,
        cert: &CertificateDer<'_>,
        _chain: &[CertificateDer<'_>],
        name: &ServerName<'_>,
        _ocsp: &[u8],
        _now: UnixTime,
    ) -> std::result::Result<ServerCertVerified, Error> {
        let reject = || Error::General("TV key did not match the paired device".into());
        if *name != ServerName::IpAddress(self.address.into()) {
            return Err(reject());
        }
        let x509 = openssl::x509::X509::from_der(cert.as_ref()).map_err(|_| reject())?;
        let key = x509
            .public_key()
            .and_then(|x| x.public_key_to_der())
            .map_err(|_| reject())?;
        let id = sha256(&key);
        if self.expected.is_some_and(|known| known != id) || self.observed.get_or_init(|| id) != &id
        {
            return Err(reject());
        }
        Ok(ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(
        &self,
        msg: &[u8],
        cert: &CertificateDer<'_>,
        sig: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, Error> {
        rustls::crypto::verify_tls12_signature(msg, cert, sig, &self.signatures)
    }
    fn verify_tls13_signature(
        &self,
        msg: &[u8],
        cert: &CertificateDer<'_>,
        sig: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, Error> {
        rustls::crypto::verify_tls13_signature(msg, cert, sig, &self.signatures)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.signatures.supported_schemes()
    }
}
fn known_neighbor(arp: &str, addr: Ipv4Addr, mac: &str) -> bool {
    mac.len() == 17
        && mac != "00:00:00:00:00:00"
        && arp.lines().any(|line| {
            let cols: Vec<_> = line.split_whitespace().collect();
            cols.len() >= 6
                && cols[0].parse::<Ipv4Addr>() == Ok(addr)
                && matches!(cols[2], "0x2" | "0x6")
                && cols[3].eq_ignore_ascii_case(mac)
        })
}
pub async fn connect(
    addr: Ipv4Addr,
    cfg: &Value,
    path: &Path,
) -> Result<tokio_rustls::client::TlsStream<tokio::net::TcpStream>> {
    let socket = tokio::net::TcpStream::connect((addr, 8002)).await?;
    let pin = path.with_file_name(format!("tv-{addr}.pin"));
    let expected = match tokio::fs::read(&pin).await {
        Ok(raw) => Some(raw.try_into().map_err(|_| anyhow::anyhow!("bad TV pin"))?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let arp = tokio::fs::read_to_string("/proc/net/arp").await?;
            ensure!(
                known_neighbor(&arp, addr, s(&cfg["tv_mac"])),
                "TV pairing unavailable"
            );
            None
        }
        Err(e) => return Err(e.into()),
    };
    let provider = rustls::crypto::aws_lc_rs::default_provider();
    let paired = Arc::new(Paired {
        address: addr,
        expected,
        observed: OnceLock::new(),
        signatures: provider.signature_verification_algorithms,
    });
    let client = ClientConfig::builder_with_provider(Arc::new(provider))
        .with_safe_default_protocol_versions()?
        .dangerous()
        .with_custom_certificate_verifier(paired.clone())
        .with_no_client_auth();
    let tls = TlsConnector::from(Arc::new(client))
        .connect(ServerName::IpAddress(addr.into()), socket)
        .await?;
    if expected.is_none() {
        private_file(
            &pin,
            paired.observed.get().context("missing TV key")?,
            false,
        )?;
    }
    Ok(tls)
}
#[test]
fn require_paired_neighbor() {
    let arp = "192.168.1.123 0x1 0x2 01:23:45:67:89:ab * eth0";
    let ip = "192.168.1.123".parse().unwrap();
    assert!(known_neighbor(arp, ip, "01:23:45:67:89:AB"));
    assert!(!known_neighbor(arp, ip, "01:23:45:67:89:00"));
    assert!(!known_neighbor(
        arp,
        "192.168.1.124".parse().unwrap(),
        "01:23:45:67:89:ab"
    ));
}
