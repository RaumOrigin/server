use std::{net::SocketAddr, path::PathBuf, sync::Arc};

use dashmap::DashMap;
use quinn::{Endpoint, Incoming};
use raum_network::channels::{event::EventChannel, rpc::RpcChannel};
use tokio::{spawn, sync::mpsc};

use crate::network::{
    client::{Client, ClientHandle, ClientId},
    error::{HandshakeError, ServerError},
    tls::get_server_config,
};

pub struct Server {
    endpoint: Endpoint,
    clients: Arc<DashMap<ClientId, ClientHandle>>,
}

impl Server {
    pub fn open(
        addr: SocketAddr,
        tls_cert_path: PathBuf,
        tls_key_path: PathBuf,
    ) -> Result<Self, ServerError> {
        let config = get_server_config(tls_cert_path, tls_key_path)?;
        let endpoint = Endpoint::server(config, addr).map_err(|err| ServerError::Endpoint(err))?;

        Ok(Server {
            endpoint,
            clients: Arc::new(DashMap::new()),
        })
    }

    pub async fn listen(&self) {
        loop {
            let Some(incoming) = self.endpoint.accept().await else {
                continue;
            };

            tracing::debug!(
                "accepted incoming connection from {}",
                incoming.remote_address()
            );

            let clients = self.clients.clone();

            spawn(async move {
                match accept_incoming(incoming).await {
                    Ok(client) => {
                        let (tx, rx) = mpsc::channel(256);

                        let handle = client.handle(tx);

                        clients.insert(client.id, handle);

                        spawn(client.run(rx));
                    }

                    Err(err) => {
                        tracing::error!("{err}");
                    }
                }
            });
        }
    }
}

async fn accept_incoming(incoming: Incoming) -> Result<Client, HandshakeError> {
    let connection = incoming
        .await
        .map_err(|err| HandshakeError::ConnectionError(err))?;

    tracing::debug!("waiting for rpc channel");
    let rpc_channel = RpcChannel::accept(&connection)
        .await
        .map_err(|err| HandshakeError::RpcChannel(err))?;

    tracing::debug!("opening event channel");
    let event_channel = EventChannel::open(&connection)
        .await
        .map_err(|err| HandshakeError::EventChannel(err))?;

    let id = ClientId::rand();
    tracing::debug!("client({}) connected", id);

    Ok(Client::new(id, connection, rpc_channel, event_channel))
}
