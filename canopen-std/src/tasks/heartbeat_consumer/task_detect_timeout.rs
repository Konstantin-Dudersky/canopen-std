use std::{sync::Arc, time::Duration};

use canopen_std_types::Instant;
use tokio::{
    sync::{Mutex, mpsc},
    time::sleep,
};

use crate::{
    Error,
    core::nmt::NmtCommand,
    objects::{self, ErrorBehaviorAction},
    tasks::try_send_and_check::TrySendAndCheck,
};

use super::HeartbeatMonitor;

const TASK_NAME: &str = "HeartbeatConsumer / TaskDetectTimeout";

pub struct TaskDetectTimeout {
    pub consume_heartbeat_time_items: Vec<objects::ConsumerHeartbeatTimeItem>,
    pub error_behavior: ErrorBehaviorAction,
    pub output_nmt_slave: mpsc::Sender<NmtCommand>,
    pub heartbeat_monitor: Arc<Mutex<HeartbeatMonitor>>,
}

impl TaskDetectTimeout {
    pub async fn run(self) -> Result<(), Error> {
        let startup = Instant::now();

        loop {
            let timeout_occured = {
                let heartbeat_monitor = self.heartbeat_monitor.lock().await;

                let mut timeout_occured = false;
                for item in &self.consume_heartbeat_time_items {
                    let last_seen = heartbeat_monitor
                        .get_last_seen_for_node(item.node_id)
                        .unwrap_or(startup);
                    if last_seen.elapsed() > item.heartbeat_time {
                        timeout_occured = true;
                        break;
                    }
                }

                timeout_occured
            };

            if timeout_occured {
                match self.error_behavior {
                    ErrorBehaviorAction::EnterPreOperational => {
                        let message = NmtCommand::EnterPreOperational;
                        self.output_nmt_slave
                            .try_send_and_check(message, TASK_NAME)?;
                    }
                    ErrorBehaviorAction::NoChange => (),
                    ErrorBehaviorAction::Stop => {
                        let message = NmtCommand::StopRemoteNode;
                        self.output_nmt_slave
                            .try_send_and_check(message, TASK_NAME)?;
                    }
                }
            }

            sleep(Duration::from_millis(100)).await
        }
    }
}
