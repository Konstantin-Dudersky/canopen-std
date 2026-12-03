use crate::{
    Error,
    types::{AccessType, EntryRecord, NodeId, Object, ObjectRecord, Value},
};

use super::{
    super::common::{decode_cob_id, encode_cob_id},
    SdoServer, SdoServerCobId,
};

impl From<SdoServer> for Object {
    fn from(value: SdoServer) -> Self {
        let cob_id_client_to_server: Value = match value.cob_id_client_to_server {
            SdoServerCobId::RelativeSelfNodeId(v) => Value::RelativeNodeId(v),
            SdoServerCobId::Specific(id) => encode_cob_id(!value.sdo_exist, false, id),
        };

        let cob_id_server_to_client: Value = match value.cob_id_server_to_client {
            SdoServerCobId::RelativeSelfNodeId(v) => Value::RelativeNodeId(v),
            SdoServerCobId::Specific(id) => encode_cob_id(!value.sdo_exist, false, id),
        };

        let node_id = value.node_id_sdo_server.raw();
        let node_id = Value::Unsigned8(node_id);

        ObjectRecord {
            index: SdoServer::INDEX_MIN + value.seq_number,
            name: SdoServer::NAME.to_string(),
            entries: vec![
                EntryRecord {
                    subindex: SdoServer::SUB_COB_ID_CLIENT_TO_SERVER,
                    description: "COB-ID client -> server (rx)".into(),
                    access_type: AccessType::Const,
                    pdo_mapping: false,
                    value: cob_id_client_to_server,
                },
                EntryRecord {
                    subindex: SdoServer::SUB_COB_ID_SERVER_TO_CLIENT,
                    description: "COB-ID server -> client (tx)".into(),
                    access_type: AccessType::Const,
                    pdo_mapping: false,
                    value: cob_id_server_to_client,
                },
                EntryRecord {
                    subindex: SdoServer::SUB_COB_NODE_ID_SDO_CLIENT,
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

impl TryFrom<&Object> for SdoServer {
    type Error = Error;

    fn try_from(obj: &Object) -> Result<Self, Self::Error> {
        let seq_number = obj.index() - SdoServer::INDEX_MIN;

        // COB-ID client -> server (rx)
        let subindex = Self::SUB_COB_ID_CLIENT_TO_SERVER;
        let entry = obj.get_entry(subindex).ok_or(Error::EntryNotFound {
            index: Self::INDEX_MIN,
            subindex,
        })?;
        let (not_valid_1, cob_id_client_to_server) = match entry.value {
            Value::Unsigned32(_) => {
                let (not_valid_1, _, cob_id) = decode_cob_id(entry.value)?;
                (not_valid_1, SdoServerCobId::Specific(cob_id))
            }
            Value::RelativeNodeId(v) => (false, SdoServerCobId::RelativeSelfNodeId(v)),
            _ => return Err(Error::TypeMismatch),
        };

        // COB-ID server -> client (tx)
        let subindex = Self::SUB_COB_ID_SERVER_TO_CLIENT;
        let entry = obj.get_entry(subindex).ok_or(Error::EntryNotFound {
            index: Self::INDEX_MIN,
            subindex,
        })?;
        let (not_valid_2, cob_id_server_to_client) = match entry.value {
            Value::Unsigned32(_) => {
                let (not_valid_2, _, cob_id) = decode_cob_id(entry.value)?;
                (not_valid_2, SdoServerCobId::Specific(cob_id))
            }
            Value::RelativeNodeId(v) => (false, SdoServerCobId::RelativeSelfNodeId(v)),
            _ => return Err(Error::TypeMismatch),
        };

        // Node-ID of the SDO client
        let subindex = Self::SUB_COB_NODE_ID_SDO_CLIENT;
        let node_id_sdo_server = match obj.get_entry(subindex) {
            Some(entry) => {
                let v = entry.value.get_unsigned8()?;
                NodeId::new(v)?
            }
            None => NodeId::BROADCAST,
        };

        Ok(Self {
            seq_number,
            sdo_exist: !not_valid_1 && !not_valid_2,
            cob_id_client_to_server,
            cob_id_server_to_client,
            node_id_sdo_server,
        })
    }
}
