mod heartbeat_monitor;
mod task_detect_timeout;
mod task_input;

use std::sync::Arc;

use embedded_can::Id;
use tokio::{
    sync::{Mutex, mpsc},
    task::JoinSet,
};
use tracing::warn;

pub use heartbeat_monitor::HeartbeatMonitor;

use crate::{MsgOut, core::nmt::NmtCommand, objects::ObjectDictionary};

pub struct TaskHeartbeatConsumer {
    pub input: mpsc::Receiver<(Id, Vec<u8>)>,
    pub output: mpsc::Sender<MsgOut>,
    pub output_nmt_slave: mpsc::Sender<NmtCommand>,
    pub od: Arc<Mutex<ObjectDictionary>>,
}

impl TaskHeartbeatConsumer {
    pub async fn run(self) -> Result<(), crate::Error> {
        let obj0x1016 = self.od.lock().await.read_consumer_heartbeat_time()?;

        let error_behavior = self
            .od
            .lock()
            .await
            .read_error_behavior()?
            .communication_error;

        let heartbeat_monitor = HeartbeatMonitor::new();
        let heartbeat_monitor = Arc::new(Mutex::new(heartbeat_monitor));

        let mut task_set = JoinSet::new();

        let task = task_input::TaskInput {
            input: self.input,
            output: self.output.clone(),
            heartbeat_monitor: heartbeat_monitor.clone(),
        };
        task_set.spawn(task.run());

        let task = task_detect_timeout::TaskDetectTimeout {
            consume_heartbeat_time_items: obj0x1016.items,
            error_behavior,
            output_nmt_slave: self.output_nmt_slave,
            heartbeat_monitor,
        };
        task_set.spawn(task.run());

        while let Some(result) = task_set.join_next().await {
            warn!("Result: {:?}", result);
        }

        Ok(())
    }
}
