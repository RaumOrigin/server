mod message;
mod network;

use std::env;
use std::error::Error;
use std::net::SocketAddr;

use tokio::runtime::Runtime;
use tracing_subscriber::EnvFilter;

use crate::network::server::Server;

fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let runtime = Runtime::new()?;

    let server_addr: SocketAddr = env::var("RAUM_SERVER_ADDR").unwrap().parse()?;
    let cert_path = env::var("RAUM_CERT_PATH").unwrap();
    let cert_key_path = env::var("RAUM_CERT_KEY_PATH").unwrap();

    println!("{} {}", cert_path, cert_key_path);

    runtime.block_on(async move {
        let server = Server::open(server_addr, cert_path, cert_key_path)
            .inspect_err(|err| tracing::error!("failed to run server: {}", err))
            .unwrap();

        server.listen().await;
    });

    Ok(())
}
