use std::sync::Arc;

use canopen_std_types::NodeId;
use embedded_can::Id;
use tokio::sync::{Mutex, mpsc};

use crate::{
    Error, MsgOut,
    core::nmt::{HEARTBEAT_COB_BASE, decode_heartbeat},
    tasks::try_send_and_check::TrySendAndCheck,
};

use super::HeartbeatMonitor;

const TASK_NAME: &str = "Heartbeat consumer / TaskInput";

pub struct TaskInput {
    pub input: mpsc::Receiver<(Id, Vec<u8>)>,
    pub output: mpsc::Sender<MsgOut>,
    pub heartbeat_monitor: Arc<Mutex<HeartbeatMonitor>>,
}

impl TaskInput {
    pub async fn run(mut self) -> Result<(), Error> {
        while let Some((id, data)) = self.input.recv().await {
            let node_id = match id {
                Id::Standard(id) => id
                    .as_raw()
                    .checked_sub(HEARTBEAT_COB_BASE)
                    .ok_or(Error::InvalidNodeId)? as u8,
                Id::Extended(_) => continue,
            };
            let node_id = NodeId::new(node_id)?;
            let state = decode_heartbeat(&[data[0]])?;

            let state = self
                .heartbeat_monitor
                .lock()
                .await
                .heartbeat_from_node(node_id, state);

            let message = MsgOut::HeartbeatMonitor { state };
            self.output.try_send_and_check(message, TASK_NAME)?;
        }
        Ok(())
    }
}
