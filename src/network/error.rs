use std::path::PathBuf;

use raum_network::error::TransportError;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ServerError {
    #[error("failed to read certificate `{path}`: {source}")]
    Certificate {
        path: PathBuf,
        #[source]
        source: quinn::rustls::pki_types::pem::Error,
    },
    #[error("failed to read private key `{path}`: {source}")]
    PrivateKey {
        path: PathBuf,
        #[source]
        source: quinn::rustls::pki_types::pem::Error,
    },
    #[error("failed to configure tls: {0}")]
    Tls(#[from] quinn::rustls::Error),
    #[error("failed to open endpoint: {0}")]
    Endpoint(#[from] std::io::Error),
}

#[derive(Error, Debug)]
pub enum HandshakeError {
    #[error("failed to connect: {0}")]
    ConnectionError(quinn::ConnectionError),
    #[error("failed to accept rpc channel: {0}")]
    RpcChannel(TransportError),
    #[error("failed to open event channel: {0}")]
    EventChannel(TransportError),
}
