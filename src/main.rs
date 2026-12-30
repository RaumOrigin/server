mod error;
mod message;
mod network;

use std::env;
use std::net::SocketAddr;
use std::path::PathBuf;

use tokio::runtime::Runtime;
use tracing_subscriber::EnvFilter;

use crate::error::Error;
use crate::network::server::Server;

fn main() -> Result<(), Error> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let runtime = Runtime::new().map_err(|err| Error::Runtime(err))?;

    let server_addr: SocketAddr = env::var("RAUM_SERVER_ADDR")?.parse()?;
    let tls_cert_path = PathBuf::from(env::var("RAUM_CERT_PATH")?);
    let tls_key_path = PathBuf::from(env::var("RAUM_CERT_KEY_PATH")?);

    runtime.block_on(async move {
        let server = Server::open(server_addr, tls_cert_path, tls_key_path)
            .inspect_err(|err| tracing::error!("failed to run server: {}", err))
            .unwrap();

        server.listen().await;
    });

    Ok(())
}
