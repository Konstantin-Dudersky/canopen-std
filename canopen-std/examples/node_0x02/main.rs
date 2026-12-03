use std::time::Duration;

use canopen_std::{
    types::{NodeId, Value},
    *,
};
use tokio::{sync::mpsc, task::JoinSet, time::sleep};
use tracing::warn;
use tracing_subscriber::{EnvFilter, Layer, layer::SubscriberExt, util::SubscriberInitExt};

#[path = "../common/mod.rs"]
mod common;

use common::{receive_can_frames, send_can_frames};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    tracing_subscriber::registry()
        .with(console_subscriber::spawn().with_filter(EnvFilter::new("tokio=trace,runtime=trace"))) // ConsoleLayer — ок
        .with(tracing_subscriber::fmt::layer().with_filter(EnvFilter::new("info")))
        .init();

    let mut task_set = JoinSet::new();

    let (tx_to_canopen, rx_to_canopen) = mpsc::channel::<MsgIn>(100);

    let (tx_from_canopen, rx_from_canopen) = mpsc::channel::<MsgOut>(100);

    // Запускаем CANopen узел
    let node: CANopenNode = CANopenNode {
        input: rx_to_canopen,
        output: tx_from_canopen,
        node_id: 0x02,
        eds_file: include_str!("/mnt/data/projects/ek_modules_eds_dbc/EDS/EK-IO-DI-v0.2.0.eds"),
        objects: vec![
            objects::SdoServer {
                seq_number: 0,
                sdo_exist: true,
                cob_id_client_to_server: objects::SdoServerCobId::RelativeSelfNodeId(0x600),
                cob_id_server_to_client: objects::SdoServerCobId::RelativeSelfNodeId(0x580),
                node_id_sdo_server: NodeId::new(1).unwrap(),
            }
            .into(),
        ],
    };

    task_set.spawn(node.run());

    // Запускаем получение CAN кадров
    task_set.spawn(receive_can_frames(tx_to_canopen.clone()));

    // Запускаем отправку CAN кадров
    task_set.spawn(send_can_frames(rx_from_canopen));

    task_set.spawn(counter(tx_to_canopen.clone()));

    while let Some(result) = task_set.join_next().await {
        warn!("Result: {:?}", result);
    }
}

pub async fn counter(tx: mpsc::Sender<MsgIn>) -> Result<(), canopen_std::Error> {
    let mut counter = 0;
    loop {
        sleep(Duration::from_millis(100)).await;
        tx.send(MsgIn::ObjectDictWrite {
            index: 0x2000,
            subindex: 0,
            value: Value::Unsigned16(counter),
        })
        .await
        .unwrap();
        counter = counter.wrapping_add(1);
    }
}
