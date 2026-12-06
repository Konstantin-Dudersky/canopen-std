//! CANopen узел

mod canopen_node;
mod cob_id_serde;
mod core;
/// Electronic Data Sheet (EDS)
pub mod eds;
mod error;
mod msg_in;
mod msg_out;
pub mod objects;
mod tasks;
pub mod types;

pub use {
    canopen_node::CANopenNode,
    core::{
        nmt::{NmtCommand, NmtState},
        object_dictionary::Address,
        sdo,
    },
    error::Error,
    msg_in::MsgIn,
    msg_out::MsgOut,
    types::{Instant, NodeId, Value},
};
