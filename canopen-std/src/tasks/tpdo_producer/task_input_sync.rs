use tokio::sync::{broadcast, mpsc};

use crate::{Error, tasks::try_send_and_check::TrySendAndCheck};

use super::int_msg::IntMsg;

const TASK_NAME: &str = "TpdoProducer / TaskInputSync";

pub struct TaskInputSync {
    pub input: broadcast::Receiver<Option<u8>>,
    pub output: mpsc::Sender<IntMsg>,
}

impl TaskInputSync {
    pub async fn run(mut self) -> Result<(), Error> {
        while let Ok(counter) = self.input.recv().await {
            self.output
                .try_send_and_check(IntMsg::Sync(counter), TASK_NAME)?
        }

        Err(Error::TaskEnded {
            description: TASK_NAME.into(),
        })
    }
}
