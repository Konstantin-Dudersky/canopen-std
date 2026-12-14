mod task_client;
mod task_timeout;

use std::{collections::HashMap, sync::Arc, time::Duration};

use canopen_std_types::{DataType, NodeId, Value};
use embedded_can::Id;
use tokio::{
    sync::{Mutex, mpsc},
    task::JoinSet,
};

use crate::{
    Error, MsgIn, MsgOut,
    objects::ObjectDictionary,
    sdo::COB_ID_SDO_SERVER_TO_CLIENT_BASE,
    tasks::{StartupInfo, try_send_and_check::TrySendAndCheck},
};

const TIMEOUT: Duration = Duration::from_millis(500);
const INT_MSG_BUFFER_SIZE: usize = 100;
const TASK_NAME: &str = "SDO client";
const REQUEST_QUEUE_CAPACITY: usize = 50;

pub struct TaskSdoClient {
    pub input: mpsc::Receiver<MsgIn>,
    pub output: mpsc::Sender<MsgOut>,
    pub od: Arc<Mutex<ObjectDictionary>>,
    pub startup_info: Arc<Mutex<StartupInfo>>,
}

impl TaskSdoClient {
    pub async fn run(mut self) -> Result<(), Error> {
        let mut startup_info: HashMap<String, String> = HashMap::new();

        let is_sdo_client_active = {
            let od = self.od.lock().await;
            let sdo_client_number = (0x1280..=0x12FF)
                .into_iter()
                .filter_map(|index| od.get_object(index))
                .count();
            sdo_client_number > 0
        };

        if !is_sdo_client_active {
            startup_info.insert("Status".into(), "disabled".into());
            self.startup_info
                .lock()
                .await
                .add_task_info(TASK_NAME, startup_info);
            while self.input.recv().await.is_some() {}

            return Err(Error::TaskEnded {
                description: TASK_NAME.into(),
            });
        }

        startup_info.insert("Status".into(), "enabled".into());
        self.startup_info
            .lock()
            .await
            .add_task_info(TASK_NAME, startup_info);

        let clients: HashMap<NodeId, mpsc::Sender<IntMsg>> = HashMap::new();
        let clients = Arc::new(Mutex::new(clients));

        let mut task_set: JoinSet<Result<(), Error>> = JoinSet::new();

        // Запускаем задачу для определения таймаута клиентского подключения
        let task: task_timeout::TaskTimeout = task_timeout::TaskTimeout {
            timeout: TIMEOUT,
            outputs: clients.clone(),
        };
        task_set.spawn(task.run());

        while let Some(msg_in) = self.input.recv().await {
            let (node_id, message) = match msg_in {
                MsgIn::FrameFromBus { cob_id, data } => {
                    let node_id = match cob_id {
                        Id::Standard(id) => id.as_raw(),
                        Id::Extended(id) => id.as_raw() as u16,
                    };
                    let node_id = node_id - COB_ID_SDO_SERVER_TO_CLIENT_BASE;
                    (node_id as u8, IntMsg::FrameFromBus { data })
                }

                MsgIn::SdoClientRead {
                    node_id,
                    index,
                    subindex,
                    datatype,
                } => (
                    node_id,
                    IntMsg::SdoRead {
                        index,
                        subindex,
                        datatype,
                    },
                ),

                MsgIn::SdoClientWrite {
                    node_id,
                    index,
                    subindex,
                    value,
                } => (
                    node_id,
                    IntMsg::SdoWrite {
                        index,
                        subindex,
                        value,
                    },
                ),

                MsgIn::NmtMasterCommand { .. } => continue,
                MsgIn::ObjectDictWrite { .. } => continue,
            };

            let node_id = NodeId::new(node_id)?;

            let mut clients: tokio::sync::MutexGuard<'_, HashMap<NodeId, mpsc::Sender<IntMsg>>> =
                clients.lock().await;

            let client = clients.entry(node_id).or_insert_with(|| {
                let (tx, rx) = mpsc::channel::<IntMsg>(INT_MSG_BUFFER_SIZE);

                let task = task_client::TaskClient {
                    node_id,
                    input: rx,
                    output: self.output.clone(),
                    request_queue_capacity: REQUEST_QUEUE_CAPACITY,
                };
                task_set.spawn(task.run());

                tx
            });

            client.try_send_and_check(message, TASK_NAME)?;
        }

        Err(Error::TaskEnded {
            description: TASK_NAME.into(),
        })
    }
}

enum IntMsg {
    FrameFromBus {
        data: Vec<u8>,
    },
    SdoRead {
        index: u16,
        subindex: u8,
        datatype: DataType,
    },
    SdoWrite {
        index: u16,
        subindex: u8,
        value: Value,
    },
    Timeout,
}
