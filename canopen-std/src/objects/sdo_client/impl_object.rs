use canopen_std_types::{AccessType, EntryRecord, Object, ObjectRecord, Value};

use super::SdoClient;

impl From<SdoClient> for Object {
    fn from(value: SdoClient) -> Self {
        let node_id = value.node_id_sdo_server.raw();
        let node_id = Value::Unsigned8(node_id);

        ObjectRecord {
            index: SdoClient::INDEX_MIN + value.seq_number,
            name: SdoClient::NAME.to_string(),
            entries: vec![
                EntryRecord {
                    subindex: SdoClient::SUB_COB_ID_CLIENT_TO_SERVER,
                    description: "COB-ID client -> server (rx)".into(),
                    access_type: AccessType::Const,
                    pdo_mapping: false,
                    value: Value::Unsigned32(0),
                },
                EntryRecord {
                    subindex: SdoClient::SUB_COB_ID_SERVER_TO_CLIENT,
                    description: "COB-ID server -> client (tx)".into(),
                    access_type: AccessType::Const,
                    pdo_mapping: false,
                    value: Value::Unsigned32(0),
                },
                EntryRecord {
                    subindex: SdoClient::SUB_COB_NODE_ID_SDO_SERVER,
                    description: "Node-ID of the SDO client".into(),
                    access_type: AccessType::Const,
                    pdo_mapping: false,
                    value: node_id,
                },
            ],
        }
        .into()
    }
}
