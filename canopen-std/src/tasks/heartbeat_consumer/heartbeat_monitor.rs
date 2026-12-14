use std::collections::HashMap;

use canopen_std_types::{Instant, NodeId};
use serde::{Deserialize, Serialize};

use crate::core::nmt::NmtState;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct HeartbeatMonitor(HashMap<NodeId, (Instant, NmtState)>);

impl HeartbeatMonitor {
    pub fn new() -> Self {
        Self(HashMap::new())
    }

    pub fn get_last_seen_for_node(&self, node_id: NodeId) -> Option<Instant> {
        self.0.get(&node_id).map(|i| i.0)
    }

    pub fn heartbeat_from_node(&mut self, node_id: NodeId, state: NmtState) -> Self {
        self.0.insert(node_id, (Instant::now(), state));
        self.clone()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&NodeId, &(Instant, NmtState))> {
        self.0.iter()
    }
}
