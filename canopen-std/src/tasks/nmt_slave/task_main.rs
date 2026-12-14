use std::sync::Arc;

use canopen_std_types::NodeId;
use tokio::sync::{Mutex, mpsc};
use tracing::info;

use crate::{
    Error, MsgOut,
    core::nmt::{BOOTUP_FRAME, NmtState, NmtStateMachine, decode_command, heartbeat_cob_id},
    tasks::try_send_and_check::TrySendAndCheck,
};

use super::int_msg::IntMsg;

const TASK_NAME: &str = "NMT Slave Task";

pub struct TaskMain {
    pub input: mpsc::Receiver<IntMsg>,
    pub output: mpsc::Sender<MsgOut>,
    pub nmt_state: Arc<Mutex<NmtStateMachine>>,
    pub node_id: NodeId,
}

impl TaskMain {
    pub async fn run(mut self) -> Result<(), Error> {
        while let Some(msg) = self.input.recv().await {
            match msg {
                IntMsg::CanFrameReceived(data) => {
                    if data.len() < 2 {
                        continue;
                    }
                    if let Ok((command, target)) = decode_command(&[data[0], data[1]])
                        && (target == NodeId::BROADCAST || target == self.node_id)
                    {
                        let mut nmt_state = self.nmt_state.lock().await;
                        let new_state = nmt_state.apply(command);
                        info!("NMT state changed by command from master: {new_state:?}");

                        let message = MsgOut::NmtStateChanged(new_state);
                        self.output.try_send_and_check(message, TASK_NAME)?;
                    }
                }
                IntMsg::PeriodicCheck => {
                    // Периодическая проверка на состояние Initialising. Если Initialising, то
                    // загружаемся

                    let mut nmt_state = self.nmt_state.lock().await;

                    if nmt_state.state() != NmtState::Initialising {
                        continue;
                    }

                    let new_state = nmt_state.boot();
                    info!("Node booted");

                    // Отправляем Boot up frame
                    let message = MsgOut::FrameToBus {
                        cob_id: heartbeat_cob_id(self.node_id),
                        data: BOOTUP_FRAME.to_vec(),
                    };
                    self.output.try_send_and_check(message, TASK_NAME)?;

                    let message = MsgOut::NmtStateChanged(new_state);
                    self.output.try_send_and_check(message, TASK_NAME)?;
                }
                IntMsg::HeartbeatConsumerCommand(nc) => {
                    let mut nmt_state = self.nmt_state.lock().await;

                    // Если не в состоянии Operational, игнорируем команду
                    if nmt_state.state() != NmtState::Operational {
                        continue;
                    }

                    let old_state = nmt_state.state();
                    let new_state = nmt_state.apply(nc);
                    if old_state != new_state {
                        info!("NMT state changed by Heartbeat consumer timeout: {new_state:?}");
                        let message = MsgOut::NmtStateChanged(new_state);
                        self.output.try_send_and_check(message, TASK_NAME)?;
                    }
                }
            }
        }
        Ok(())
    }
}
