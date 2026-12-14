use serde::{Deserialize, Serialize};

/// 0x2101: Node address
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct NodeId {
    /// Адрес узла
    pub node_id: canopen_std_types::NodeId,
}

impl NodeId {
    /// Index (нестандартный, но часто используется)
    pub const INDEX: u16 = 0x2101;

    /// Name
    pub const NAME: &str = "Node address";
}
