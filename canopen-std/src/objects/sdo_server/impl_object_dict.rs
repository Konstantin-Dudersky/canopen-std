use crate::{Error, objects::ObjectDictionary};

use super::SdoServer;

impl ObjectDictionary {
    pub fn read_sdo_server(&self, seq_number: u16) -> Result<SdoServer, Error> {
        let index = seq_number + SdoServer::INDEX_MIN;

        let obj = self.get_object(index);

        let Some(obj) = obj else {
            return Ok(SdoServer::default());
        };

        let v: SdoServer = obj.try_into()?;

        Ok(v)
    }
}
