use canopen_std_types::Value;
use serde::{Deserialize, Serialize};

use crate::{core::nmt::NmtState, tasks::HeartbeatMonitor};

use super::cob_id_serde;

/// Исходящее сообщение работы CANopen узла
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub enum MsgOut {
    /// Исходящий CAN-фрейм для передачи в шину
    FrameToBus {
        /// Идентификатор
        #[serde(with = "cob_id_serde")]
        cob_id: embedded_can::Id,
        /// Данные
        data: Vec<u8>,
    },

    /// Изменилось состояние узла через управление NMT
    NmtStateChanged(NmtState),

    /// Получено SYNC сообщение
    SyncReceived {
        /// Значение счётчика, которое передаётся в SYNC сообщении. Если счётчик не рассылается, то
        /// counter=None
        counter: Option<u8>,
    },

    /// Измененный объект из словаря (через SDO, RPDO)
    ObjectChanged {
        /// Индекс объектного словаря
        index: u16,
        /// Подиндекс объектного словаря
        subindex: u8,
        /// Новое значение
        value: Value,
    },

    /// Результат чтения данных удалённого узла через канал SDO
    SdoClientReadResponse {
        /// Адрес целевого узла
        node_id: u8,
        /// Индекс объектного словаря
        index: u16,
        /// Подиндекс объектного словаря
        subindex: u8,
        /// Прочитанное значение
        value: Value,
    },

    /// Информация о состоянии узлов, полученная через Heartbeat
    HeartbeatMonitor {
        /// Информация о состоянии узлов, полученная через Heartbeat
        state: HeartbeatMonitor,
    },
}
