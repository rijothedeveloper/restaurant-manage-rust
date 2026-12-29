use rcgen::{BasicConstraints, CertificateParams, IsCa, Issuer, KeyPair, KeyUsagePurpose};
use std::{
    fs::{self, DirBuilder, Permissions},
    os::unix::fs::{DirBuilderExt, PermissionsExt},
    path::PathBuf,
    time::Duration,
};

pub const API: &str = "api.logicshades.test";
pub const ORDER: &str = "order.logicshades.test";

pub struct Certificates {
    pub dir: PathBuf,
    pub root: rcgen::Certificate,
}

impl Certificates {
    pub fn new() -> Self {
        let dir = std::env::temp_dir().join(uuid::Uuid::now_v7().to_string());
        DirBuilder::new().mode(0o700).create(&dir).unwrap();
        let mut ca = CertificateParams::default();
        ca.distinguished_name
            .push(rcgen::DnType::CommonName, uuid::Uuid::now_v7().to_string());
        ca.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        ca.key_usages = vec![KeyUsagePurpose::KeyCertSign];
        let signing = KeyPair::generate().unwrap();
        let root = ca.self_signed(&signing).unwrap();
        let issuer = Issuer::new(ca, signing);
        let files = Self { dir, root };
        for host in [API, ORDER] {
            let key = KeyPair::generate().unwrap();
            let mut params = CertificateParams::new(vec![host.to_owned()]).unwrap();
            params.use_authority_key_identifier_extension = true;
            let cert = params.signed_by(&key, &issuer).unwrap();
            fs::write(files.dir.join(host), cert.pem()).unwrap();
            let path = files.dir.join(format!("{host}.key"));
            fs::write(&path, key.serialize_pem()).unwrap();
            fs::set_permissions(path, Permissions::from_mode(0o600)).unwrap();
        }
        files
    }

    pub fn client(&self, port: u16) -> reqwest::Client {
        let address = ([127, 0, 0, 1], port).into();
        reqwest::Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(6))
            .resolve(API, address)
            .resolve(ORDER, address)
            .tls_certs_only([reqwest::Certificate::from_der(self.root.der()).unwrap()])
            .build()
            .unwrap()
    }
}

impl Drop for Certificates {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.dir).unwrap();
    }
}
