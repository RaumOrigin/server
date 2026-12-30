use std::fmt::{self, Display, Formatter};

use quinn::{Connection, SendStream};
use raum_network::channels::{event::EventChannel, rpc::RpcChannel};
use tokio::{
    select,
    sync::mpsc::{Receiver, Sender},
};

use crate::message::Message;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ClientId(u64);

impl ClientId {
    pub fn rand() -> Self {
        Self(rand::random())
    }
}

impl Display for ClientId {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{:016x}", self.0)
    }
}

#[derive(Debug, Clone)]
pub struct ClientHandle {
    pub id: ClientId,
    pub tx: Sender<Message>,
}

pub struct Client {
    pub id: ClientId,
    connection: Connection,
    rpc_channel: RpcChannel,
    event_channel: EventChannel<SendStream>,
}

impl Client {
    pub fn new(
        id: ClientId,
        connection: Connection,
        rpc_channel: RpcChannel,
        event_channel: EventChannel<SendStream>,
    ) -> Self {
        Client {
            id,
            connection,
            rpc_channel,
            event_channel,
        }
    }

    pub fn handle(&self, tx: Sender<Message>) -> ClientHandle {
        ClientHandle { id: self.id, tx }
    }

    pub async fn run(mut self, rx: Receiver<Message>) {
        loop {
            select! {
                rpc_result = self.rpc_channel.receive() => match rpc_result {
                    Ok(rpc_message) => tracing::info!("got rpc message from {:?}: {:?}", self.id, rpc_message),
                    Err(rpc_error) => tracing::error!("failed to receive rpc message from {:?}: {}", self.id, rpc_error),
                }
            }
        }
    }
}
