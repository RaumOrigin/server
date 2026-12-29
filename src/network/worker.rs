use std::net::SocketAddr;

use tokio::runtime::Runtime;

use crate::network::{error::ServerError, server::Server};

pub struct NetworkWorker {
    server: Server,
}

impl NetworkWorker {
    pub fn new(
        addr: SocketAddr,
        cert_path: String,
        cert_key_path: String,
    ) -> Result<Self, ServerError> {
        let server = Server::open(addr, cert_path, cert_key_path)?;

        Ok(NetworkWorker { server })
    }

    pub fn run(&self, runtime: Runtime) {}
}
