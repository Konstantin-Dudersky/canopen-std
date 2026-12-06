use crate::Value;

use super::NodeId;

impl From<NodeId> for Value {
    fn from(value: NodeId) -> Self {
        Value::Unsigned8(value.node_id.raw())
    }
}

impl TryFrom<&Value> for NodeId {
    type Error = crate::Error;

    fn try_from(value: &Value) -> Result<Self, Self::Error> {
        let node_id = value.get_unsigned8()?;
        let node_id = crate::NodeId::new(node_id)?;
        Ok(Self { node_id })
    }
}

impl TryFrom<Value> for NodeId {
    type Error = crate::Error;

    fn try_from(value: Value) -> Result<Self, Self::Error> {
        Self::try_from(&value)
    }
}
