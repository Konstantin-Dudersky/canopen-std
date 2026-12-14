use serde::{Deserialize, Serialize};

use canopen_std_types::{DataType, Value};

use crate::core::nmt::NmtCommand;

use super::cob_id_serde;

/// Входящее сообщение для работы CANopen узла
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub enum MsgIn {
    /// Входящий CAN-фрейм из шины
    FrameFromBus {
        /// Идентификатор
        #[serde(with = "cob_id_serde")]
        cob_id: embedded_can::Id,
        /// Данные
        data: Vec<u8>,
    },

    /// Команда от мастера NMT для управления состоянем узлов сети
    NmtMasterCommand {
        /// Адрес целевого узла. Для управления всеми узлами node_id=0
        node_id: u8,
        /// Команда
        command: NmtCommand,
    },

    /// Изменить запись в объектном словаре
    ObjectDictWrite {
        /// Индекс
        index: u16,
        /// Подиндекс
        subindex: u8,
        /// Новое значение
        value: Value,
    },

    /// Чтение данных удалённого узла через канал SDO
    SdoClientRead {
        /// Адрес целевого узла
        node_id: u8,
        /// Индекс объектного словаря
        index: u16,
        /// Подиндекс объектного словаря
        subindex: u8,
        /// Тип данных
        datatype: DataType,
    },

    /// Запись данных удалённого узла через канал SDO
    SdoClientWrite {
        /// Адрес целевого узла
        node_id: u8,
        /// Индекс объектного словаря
        index: u16,
        /// Подиндекс объектного словаря
        subindex: u8,
        /// Значение для записи
        value: Value,
    },
}
