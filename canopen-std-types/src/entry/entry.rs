use super::{AccessType, Value};

/// Структура, представляющая собой элемент в словаре объектов.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// Подиндекс в объекте
    pub subindex: u8,

    /// Descriptive name of the sub-index (field only used for arrays, records and structures)
    pub description: Option<String>,

    /// Data type classification (field only used for records and structures)
    pub access_type: AccessType,

    /// Признак, что подиндекс используется в PDO
    pub pdo_mapping: bool,

    /// Значение
    pub value: Value,
}
