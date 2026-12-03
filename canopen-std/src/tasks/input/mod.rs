use std::{collections::HashMap, sync::Arc};

use embedded_can::{Id, StandardId};
use tokio::sync::{Mutex, mpsc};

use crate::{
    Error, MsgIn,
    core::{
        nmt::{HEARTBEAT_COB_BASE, NMT_COMMAND_COB_ID, NmtCommand},
        sync::{self, SYNC_COB_ID},
    },
    objects::ObjectDictionary,
    tasks::try_send_and_check::TrySendAndCheck,
    types::Value,
};

pub const TASK_NAME: &str = "Input";

pub struct Input {
    pub input: mpsc::Receiver<MsgIn>,
    pub outputs_sdo_server: HashMap<Id, mpsc::Sender<(Id, Vec<u8>)>>,
    pub output_nmt_slave: mpsc::Sender<Vec<u8>>,
    pub output_heartbeat_consumer: mpsc::Sender<Id>,
    pub output_nmt_master: mpsc::Sender<(u8, NmtCommand)>,
    pub output_sync_consumer: mpsc::Sender<Option<u8>>,
    pub output_od_change: mpsc::Sender<(u16, u8, Value)>,
    pub outputs_rpdo_consumer: HashMap<Id, mpsc::Sender<Vec<u8>>>,
    pub output_sdo_client: mpsc::Sender<MsgIn>,
    pub od: Arc<Mutex<ObjectDictionary>>,
}

impl Input {
    pub async fn run(mut self) -> Result<(), Error> {
        let cob_id_nmt: Id = NMT_COMMAND_COB_ID;

        let cob_id_sync: Id = SYNC_COB_ID;

        let cob_id_heartbeat_min: Id = StandardId::new(HEARTBEAT_COB_BASE + 0x01)
            .ok_or(Error::InvalidCobId)?
            .into();
        let cob_id_heartbeat_max: Id = StandardId::new(HEARTBEAT_COB_BASE + 0x7F)
            .ok_or(Error::InvalidCobId)?
            .into();

        let cob_id_sdo_server_to_client_min: Id =
            StandardId::new(0x581).ok_or(Error::InvalidCobId)?.into();
        let cob_id_sdo_server_to_client_max: Id =
            StandardId::new(0x5FF).ok_or(Error::InvalidCobId)?.into();

        // Вектор идентификаторов запросов SDO client -> server
        let cob_ids_sdo_server = self.outputs_sdo_server.keys().cloned().collect::<Vec<_>>();

        // Вектор идентификаторов RPDO
        let cob_ids_rpdo = self
            .outputs_rpdo_consumer
            .keys()
            .cloned()
            .collect::<Vec<_>>();

        while let Some(msg_in) = self.input.recv().await {
            tracing::trace!("TaskInput: start");
            match &msg_in {
                MsgIn::FrameFromBus { cob_id, data } => {
                    if *cob_id == cob_id_nmt {
                        // NMT command from master
                        self.output_nmt_slave.try_send_and_check(
                            data.clone(),
                            &format!("{TASK_NAME}, output_nmt_slave"),
                        )?;
                    } else if *cob_id == cob_id_sync {
                        // SYNC
                        let data = sync::decode(data)?;
                        self.output_sync_consumer.try_send_and_check(
                            data,
                            &format!("{TASK_NAME}, output_sync_consumer"),
                        )?;
                    } else if cob_ids_sdo_server.contains(cob_id) {
                        // SDO client -> server
                        self.outputs_sdo_server
                            .get(cob_id)
                            .unwrap()
                            .try_send_and_check(
                                (*cob_id, data.clone()),
                                &format!("{TASK_NAME}, outputs_sdo_server"),
                            )?;
                    } else if *cob_id >= cob_id_heartbeat_min && *cob_id <= cob_id_heartbeat_max {
                        // Heartbeat
                        self.output_heartbeat_consumer.try_send_and_check(
                            *cob_id,
                            &format!("{TASK_NAME}, output_heartbeat_consumer"),
                        )?;
                    } else if cob_id >= &cob_id_sdo_server_to_client_min
                        && cob_id <= &cob_id_sdo_server_to_client_max
                    {
                        // SDO server -> client
                        self.output_sdo_client.try_send_and_check(
                            msg_in,
                            &format!("{TASK_NAME}, output_sdo_client"),
                        )?;
                    } else if cob_ids_rpdo.contains(cob_id) {
                        // RPDO
                        for (cob_id_rpdo, tx) in &self.outputs_rpdo_consumer {
                            if cob_id == cob_id_rpdo {
                                tx.try_send_and_check(
                                    data.clone(),
                                    &format!("{TASK_NAME}, cob_id_rpdo"),
                                )?;
                                break;
                            }
                        }
                    }
                }
                MsgIn::NmtMasterCommand {
                    node_id: target,
                    command,
                } => {
                    self.output_nmt_master
                        .try_send_and_check((*target, *command), TASK_NAME)?;
                }

                MsgIn::ObjectDictWrite {
                    index,
                    subindex,
                    value,
                } => self
                    .output_od_change
                    .try_send_and_check((*index, *subindex, *value), TASK_NAME)?,

                MsgIn::SdoClientRead { .. } => {
                    self.output_sdo_client
                        .try_send_and_check(msg_in, TASK_NAME)?;
                }

                MsgIn::SdoClientWrite { .. } => {
                    self.output_sdo_client
                        .try_send_and_check(msg_in, TASK_NAME)?;
                }
            }
            tracing::trace!("TaskInput: end");
        }

        Err(Error::TaskEnded {
            description: TASK_NAME.to_string(),
        })
    }
}
