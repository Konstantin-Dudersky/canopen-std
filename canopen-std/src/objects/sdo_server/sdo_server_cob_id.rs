use embedded_can::Id;

/// COB-ID запроса или ответа от SDO сервера
#[derive(Clone, Debug, PartialEq)]
pub enum SdoServerCobId {
    /// COB-ID рассчитывается на основе ID узла и номера SDO (seq_number).
    RelativeSelfNodeId(u16),

    /// Явно заданный COB-ID
    Specific(Id),
}
