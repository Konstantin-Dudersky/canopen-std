use tokio::sync::{broadcast, mpsc};

use crate::{Error, tasks::try_send_and_check::TrySendAndCheck};

use super::int_msg::IntMsg;

const TASK_NAME: &str = "TpdoProducer/TaskInputOdChanged";

pub struct TaskInputOdChanged {
    pub input: broadcast::Receiver<()>,
    pub output: mpsc::Sender<IntMsg>,
}

impl TaskInputOdChanged {
    pub async fn run(mut self) -> Result<(), Error> {
        while self.input.recv().await.is_ok() {
            self.output
                .try_send_and_check(IntMsg::OdChanged, TASK_NAME)?;
        }
        Err(Error::TaskEnd(TASK_NAME))
    }
}
