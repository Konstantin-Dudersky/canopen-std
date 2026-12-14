use canopen_std_types::{AccessType, Error, Object, ObjectVar, Value};

use super::NodeId;

impl From<NodeId> for Object {
    fn from(value: NodeId) -> Self {
        let value = Value::Unsigned8(value.node_id.raw());

        ObjectVar {
            index: NodeId::INDEX,
            name: NodeId::NAME.to_string(),
            access_type: AccessType::Rw,
            pdo_mapping: false,
            value,
        }
        .into()
    }
}

impl TryFrom<&Object> for NodeId {
    type Error = Error;

    fn try_from(obj: &Object) -> Result<Self, Self::Error> {
        let entry = obj.get_entry(0).ok_or(Error::EntryNotFound {
            index: Self::INDEX,
            subindex: 0,
        })?;

        let time = entry.value.get_unsigned8()?;
        let node_id = canopen_std_types::NodeId::new(time)?;
        Ok(NodeId { node_id })
    }
}
