use canopen_std_types::{Error, NodeId};
use embedded_can::{Id, StandardId};

use super::SdoServerCobId;

/// 0x1200: SDO server parameter
pub struct SdoServer {
    /// Порядковый номер SDO сервера, начиная с 0
    pub seq_number: u16,

    /// 1 = SDO сервер активен
    pub sdo_exist: bool,

    /// COB-ID client -> server (rx)
    pub cob_id_client_to_server: SdoServerCobId,

    /// COB-ID server -> client (tx)
    pub cob_id_server_to_client: SdoServerCobId,

    /// Node-ID of the SDO client
    pub node_id_sdo_server: NodeId,
}

impl SdoServer {
    /// Index in CiA302
    pub const INDEX_MIN: u16 = 0x1200;
    pub const INDEX_MAX: u16 = 0x127F;

    pub const SUB_COB_ID_CLIENT_TO_SERVER: u8 = 1;
    pub const SUB_COB_ID_SERVER_TO_CLIENT: u8 = 2;
    pub const SUB_COB_NODE_ID_SDO_CLIENT: u8 = 3;

    /// Name in CiA302
    pub const NAME: &str = "SDO server parameter";

    pub fn cob_id_client_to_server_for_node(&self, node_id: NodeId) -> Result<Id, Error> {
        match self.cob_id_client_to_server {
            SdoServerCobId::RelativeSelfNodeId(v) => {
                let cob_id = v as u32 + node_id.raw() as u32;
                let id = StandardId::new(cob_id as u16).ok_or(Error::InvalidCobId)?;
                Ok(id.into())
            }
            SdoServerCobId::Specific(id) => Ok(id),
        }
    }

    pub fn cob_id_server_to_client_for_node(&self, node_id: NodeId) -> Result<Id, Error> {
        match self.cob_id_server_to_client {
            SdoServerCobId::RelativeSelfNodeId(v) => {
                let cob_id = v as u32 + node_id.raw() as u32;
                let id = StandardId::new(cob_id as u16).ok_or(Error::InvalidCobId)?;
                Ok(id.into())
            }
            SdoServerCobId::Specific(id) => Ok(id),
        }
    }
}

impl Default for SdoServer {
    fn default() -> Self {
        Self {
            seq_number: 0,
            sdo_exist: false,
            cob_id_client_to_server: SdoServerCobId::Specific(Id::Standard(StandardId::ZERO)),
            cob_id_server_to_client: SdoServerCobId::Specific(Id::Standard(StandardId::ZERO)),
            node_id_sdo_server: NodeId::BROADCAST,
        }
    }
}
