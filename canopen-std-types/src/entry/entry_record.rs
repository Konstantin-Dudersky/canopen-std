use super::{AccessType, Entry, Value};

/// Структура, представляющая собой элемент объекте с типом `RECORD`.
pub struct EntryRecord {
    /// Подиндекс в объекте
    pub subindex: u8,

    /// Descriptive name of the sub-index
    pub description: String,

    /// Data type classification (field only used for records and structures)
    pub access_type: AccessType,

    /// Признак, что подиндекс используется в PDO
    pub pdo_mapping: bool,

    /// Значение
    pub value: Value,
}

impl From<EntryRecord> for Entry {
    fn from(value: EntryRecord) -> Self {
        Self {
            subindex: value.subindex,
            description: Some(value.description),
            access_type: value.access_type,
            pdo_mapping: value.pdo_mapping,
            value: value.value,
        }
    }
}
