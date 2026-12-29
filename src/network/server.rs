use std::{
    net::SocketAddr,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

use dashmap::DashMap;
use quinn::{
    Endpoint, Incoming, ServerConfig,
    rustls::pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject},
};
use raum_network::channels::{event::EventChannel, rpc::RpcChannel};
use tokio::{spawn, sync::mpsc};

use crate::network::{
    client::{Client, ClientHandle, ClientId},
    error::{HandshakeError, ServerError},
};

pub struct Server {
    endpoint: Endpoint,
    client_index: AtomicU64,
    clients: Arc<DashMap<ClientId, ClientHandle>>,
}

impl Server {
    pub fn open(
        addr: SocketAddr,
        cert_path: String,
        cert_key_path: String,
    ) -> Result<Self, ServerError> {
        let cert =
            CertificateDer::from_pem_file(cert_path).map_err(|err| ServerError::FailedCert(err))?;
        let key = PrivateKeyDer::from_pem_file(cert_key_path)
            .map_err(|err| ServerError::FailedPrivateKey(err))?;
        let config = ServerConfig::with_single_cert(vec![cert], key)
            .map_err(|err| ServerError::TlsError(err))?;
        let endpoint = Endpoint::server(config, addr).map_err(|err| ServerError::Endpoint(err))?;

        Ok(Server {
            endpoint,
            client_index: AtomicU64::new(0),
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
            let id = ClientId(self.client_index.fetch_add(1, Ordering::Relaxed) as u32);

            tracing::debug!(
                "created client id ({:?}) for {}",
                id,
                incoming.remote_address()
            );

            spawn(async move {
                match accept_incoming(id, incoming).await {
                    Ok(client) => {
                        let (tx, rx) = mpsc::channel(256);

                        let handle = client.handle(tx);

                        clients.insert(id, handle);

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

async fn accept_incoming(id: ClientId, incoming: Incoming) -> Result<Client, HandshakeError> {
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

    tracing::debug!("client opened successfully");

    Ok(Client::new(id, connection, rpc_channel, event_channel))
}
