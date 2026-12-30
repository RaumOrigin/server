use std::{env, io, net};

use crate::network::error::ServerError;

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("missing environment variable: {0}")]
    MissingEnv(#[from] env::VarError),

    #[error("invalid server address: {0}")]
    InvalidAddress(#[from] net::AddrParseError),

    #[error("failed to create runtime: {0}")]
    Runtime(io::Error),

    #[error(transparent)]
    Server(#[from] ServerError),
}
