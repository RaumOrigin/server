use raum_core::protocol::{event::EventMessage, rpc::RpcMessage};

#[derive(Debug)]
pub enum Message {
    Rpc(RpcMessage),
    Event(EventMessage),
}
