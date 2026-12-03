use embedded_can::{ExtendedId, Id, StandardId};
use serde::{Deserialize, Deserializer, Serializer, de};

const EXTENDED_FLAG: u32 = 1 << 31;

// Сигнатура фиксирована: serde ждёт именно fn(&T, S) -> Result<S::Ok, S::Error>,
// где T — тип поля. Здесь это Id.
pub fn serialize<S: Serializer>(id: &Id, serializer: S) -> Result<S::Ok, S::Error> {
    match id {
        Id::Standard(sid) => serializer.serialize_u16(sid.as_raw()),
        Id::Extended(eid) => serializer.serialize_u32(EXTENDED_FLAG | eid.as_raw()),
    }
}

// Сигнатура: fn(D) -> Result<T, D::Error>. Возвращаем Id —
// именно его serde подставит в поле структуры.
pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Id, D::Error> {
    let raw = u32::deserialize(deserializer)?;

    if raw & EXTENDED_FLAG != 0 {
        ExtendedId::new(raw & 0x1FFF_FFFF)
            .map(Id::Extended)
            .ok_or_else(|| de::Error::custom("неверный расширенный CAN ID"))
    } else {
        StandardId::new(raw as u16)
            .map(Id::Standard)
            .ok_or_else(|| de::Error::custom("неверный стандартный CAN ID"))
    }
}
