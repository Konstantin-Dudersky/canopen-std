use std::sync::Arc;

use canopen_std_types::Value;
use tokio::sync::{Mutex, broadcast, mpsc};

use crate::{Error, objects::ObjectDictionary};

pub const TASK_NAME: &str = "TaskOdChange";

pub struct TaskOdChange {
    pub input: mpsc::Receiver<(u16, u8, Value)>,
    pub output: broadcast::Sender<()>,
    pub od: Arc<Mutex<ObjectDictionary>>,
}

impl TaskOdChange {
    pub async fn run(mut self) -> Result<(), Error> {
        while let Some((index, subindex, value)) = self.input.recv().await {
            tracing::trace!("TaskOdChange: start");
            {
                let mut od = self.od.lock().await;
                od.set(index, subindex, value)?;
            }

            self.output.send(()).map_err(|_| Error::SendChannelClosed)?;
            tracing::trace!("TaskOdChange: end");
        }

        Err(Error::TaskEnded {
            description: TASK_NAME.to_string(),
        })
    }
}
