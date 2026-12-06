use tokio::sync::mpsc;

use crate::{Error, tasks::try_send_and_check::TrySendAndCheck};

use super::int_msg::IntMsg;

pub struct TaskInput {
    pub input: mpsc::Receiver<Vec<u8>>,
    pub output: mpsc::Sender<IntMsg>,
}

impl TaskInput {
    pub async fn run(mut self) -> Result<(), Error> {
        while let Some(data) = self.input.recv().await {
            let message = IntMsg::CanFrameReceived(data);
            self.output
                .try_send_and_check(message, "NMT slave / input")?;
        }

        Ok(())
    }
}
