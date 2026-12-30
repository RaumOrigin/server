use raum_network::error::TransportError;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ServerError {
    #[error("failed to get certificate: {0}")]
    FailedCert(quinn::rustls::pki_types::pem::Error),
    #[error("failed to get key: {0}")]
    FailedPrivateKey(quinn::rustls::pki_types::pem::Error),
    #[error("failed tls: {0}")]
    TlsError(quinn::rustls::Error),
    #[error("failed to open endpoint: {0}")]
    Endpoint(std::io::Error),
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
