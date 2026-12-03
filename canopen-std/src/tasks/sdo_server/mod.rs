use std::{collections::HashMap, sync::Arc};

use embedded_can::Id;
use tokio::sync::{Mutex, mpsc};
use tracing::warn;

use crate::{
    Error, MsgOut,
    core::{nmt::NmtStateMachine, sdo::server::SdoServer},
    objects::{self, ObjectDictionary},
    tasks::try_send_and_check::TrySendAndCheck,
};

use super::{StartupInfo, startup_info::id_to_string};

const TASK_NAME: &str = "SDO server";

pub struct TaskSdoServer {
    pub input: mpsc::Receiver<(Id, Vec<u8>)>,
    pub output: mpsc::Sender<MsgOut>,
    pub od: Arc<Mutex<ObjectDictionary>>,
    pub nmt_state: Arc<Mutex<NmtStateMachine>>,
    pub startup_info: Arc<Mutex<StartupInfo>>,
    pub obj_sdo_server: objects::SdoServer,
}

impl TaskSdoServer {
    pub async fn run(mut self) -> Result<(), Error> {
        let node_id = self.od.lock().await.node_id;
        let request_cob_id = self
            .obj_sdo_server
            .cob_id_client_to_server_for_node(node_id)?;

        let response_cob_id = self
            .obj_sdo_server
            .cob_id_server_to_client_for_node(node_id)?;

        let startup_info: HashMap<String, String> = HashMap::from_iter([
            ("Request COB-ID".into(), id_to_string(request_cob_id)),
            ("Response COB-ID".into(), id_to_string(response_cob_id)),
        ]);
        self.startup_info
            .lock()
            .await
            .add_task_info(TASK_NAME, startup_info);

        let mut sdo_server = SdoServer::new(request_cob_id, response_cob_id);

        while let Some((id, data)) = self.input.recv().await {
            if !self.nmt_state.lock().await.is_sdo_server_enabled() {
                continue;
            }

            if id != request_cob_id {
                continue;
            }

            let (frame_to_bus, last_write) = {
                let mut od = self.od.lock().await;
                let frame_to_bus = sdo_server.on_frame(&mut od, &data);

                let last_write = sdo_server.take_write().and_then(|a| {
                    let entry = od.get_entry(a.index, a.subindex);
                    entry.map(|e| (a.index, e))
                });
                (frame_to_bus, last_write)
            };

            match frame_to_bus {
                Some(v) => {
                    let msg_out = MsgOut::FrameToBus {
                        cob_id: sdo_server.response_cob_id(),
                        data: v.to_vec(),
                    };
                    self.output.try_send_and_check(msg_out, TASK_NAME)?;
                }
                None => warn!("No response for SDO request"),
            };

            if let Some((index, entry)) = last_write {
                let msg_out = MsgOut::ObjectChanged {
                    index,
                    subindex: entry.subindex,
                    value: entry.value,
                };
                self.output.try_send_and_check(msg_out, TASK_NAME)?;
            }
        }

        Err(Error::TaskEnded {
            description: TASK_NAME.into(),
        })
    }
}
