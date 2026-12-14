use canopen_std_types::NodeId;
use embedded_can::{Id, StandardId};

/// 0x1280 .. 0x12FF: SDO client parameter
pub struct SdoClient {
    /// Порядковый номер SDO клиента, начиная с 0
    pub seq_number: u16,

    /// 1 = SDO сервер активен
    pub sdo_exist: bool,

    /// COB-ID client -> server (rx)
    pub cob_id_client_to_server: Id,

    /// COB-ID server -> client (tx)
    pub cob_id_server_to_client: Id,

    /// Node-ID of the SDO client
    pub node_id_sdo_server: NodeId,
}

impl SdoClient {
    /// Index (min) in CiA302
    pub const INDEX_MIN: u16 = 0x1280;
    /// Index (max) in CiA302
    pub const INDEX_MAX: u16 = 0x12FF;

    pub const SUB_COB_ID_CLIENT_TO_SERVER: u8 = 1;
    pub const SUB_COB_ID_SERVER_TO_CLIENT: u8 = 2;
    pub const SUB_COB_NODE_ID_SDO_SERVER: u8 = 3;

    /// Name in CiA302
    pub const NAME: &str = "SDO client parameter";
}

impl Default for SdoClient {
    fn default() -> Self {
        Self {
            seq_number: 0,
            sdo_exist: false,
            cob_id_client_to_server: Id::Standard(StandardId::ZERO),
            cob_id_server_to_client: Id::Standard(StandardId::ZERO),
            node_id_sdo_server: NodeId::new(1).unwrap(),
        }
    }
}
