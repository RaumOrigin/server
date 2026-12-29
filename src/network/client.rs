use quinn::{Connection, SendStream};
use raum_network::channels::{event::EventChannel, rpc::RpcChannel};
use tokio::{select, sync::mpsc::Sender};

use crate::message::Message;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub struct ClientId(pub u32);

pub struct Client {
    pub id: ClientId,
    pub connection: Connection,
    pub rpc_channel: RpcChannel,
    pub event_channel: EventChannel<SendStream>,
}

impl Client {
    pub async fn run(&mut self, message_tx: Sender<Message>) {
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
