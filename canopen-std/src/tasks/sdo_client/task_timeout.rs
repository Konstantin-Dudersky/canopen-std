use std::{collections::HashMap, sync::Arc, time::Duration};

use canopen_std_types::NodeId;
use tokio::{
    sync::{Mutex, mpsc},
    time::sleep,
};

use crate::{Error, tasks::try_send_and_check::TrySendAndCheck};

use super::IntMsg;

const TASK_NAME: &str = "SDO client / Timeout";

pub struct TaskTimeout {
    pub timeout: Duration,
    pub outputs: Arc<Mutex<HashMap<NodeId, mpsc::Sender<IntMsg>>>>,
}

impl TaskTimeout {
    pub async fn run(self) -> Result<(), Error> {
        loop {
            sleep(self.timeout).await;
            for output in self.outputs.lock().await.values() {
                let message = IntMsg::Timeout;
                output.try_send_and_check(message, TASK_NAME)?;
            }
        }
    }
}
