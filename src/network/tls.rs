use std::path::PathBuf;

use quinn::{
    ServerConfig,
    rustls::pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject},
};

use crate::network::error::ServerError;

pub fn get_server_config(
    cert_path: PathBuf,
    key_path: PathBuf,
) -> Result<ServerConfig, ServerError> {
    let cert =
        CertificateDer::from_pem_file(&cert_path).map_err(|err| ServerError::Certificate {
            path: cert_path,
            source: err,
        })?;

    let key = PrivateKeyDer::from_pem_file(&key_path).map_err(|err| ServerError::PrivateKey {
        path: key_path,
        source: err,
    })?;

    Ok(ServerConfig::with_single_cert(vec![cert], key)?)
}
