use canopen_std_types::Error;

use crate::objects::ObjectDictionary;

use super::TpdoCommunication;

impl ObjectDictionary {
    pub fn read_tpdo_communication(&self, seq_number: u16) -> Result<TpdoCommunication, Error> {
        let index = TpdoCommunication::INDEX_BASE + seq_number;

        let obj = self.get_object(index);

        let Some(obj) = obj else {
            return Ok(TpdoCommunication::default());
        };

        let v: TpdoCommunication = obj.try_into()?;

        Ok(v)
    }
}
