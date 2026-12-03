use tokio::sync::mpsc::{self, error::TrySendError};
use tracing::warn;

use crate::Error;

/// Отправка в выходной канал и проверка результата
pub trait TrySendAndCheck<TMsg> {
    /// Проверить емкость канала и выдать предупреждение, если канал заполнен
    ///
    /// Возвращает true, если емкость меньше заданного уровня
    fn try_send_and_check(&self, message: TMsg, task_name: &str) -> Result<(), Error>;
}

impl<TMsg> TrySendAndCheck<TMsg> for mpsc::Sender<TMsg> {
    fn try_send_and_check(&self, message: TMsg, task_name: &str) -> Result<(), Error> {
        let result = self.try_send(message);
        match result {
            Ok(_) => Ok(()),
            Err(TrySendError::Closed(_)) => {
                warn!("Send channel in task {} is closed", task_name);
                Err(Error::SendChannelClosed)
            }
            Err(TrySendError::Full(_)) => {
                warn!("Send channel in task {} is full", task_name);
                Err(Error::SendChannelFull)
            }
        }
    }
}
