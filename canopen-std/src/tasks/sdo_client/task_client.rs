use std::collections::VecDeque;

use canopen_std_types::{DataType, NodeId, Value};
use embedded_can::{Id, StandardId};
use tokio::sync::mpsc;
use tracing::warn;

use crate::{
    Error, MsgOut,
    core::sdo::SdoClient,
    sdo::{COB_ID_SDO_CLIENT_TO_SERVER_BASE, COB_ID_SDO_SERVER_TO_CLIENT_BASE, client::SdoEvent},
    tasks::try_send_and_check::TrySendAndCheck,
};

use super::IntMsg;

const TASK_NAME: &str = "SDO client / Client ";

pub struct TaskClient {
    pub node_id: NodeId,
    pub input: mpsc::Receiver<IntMsg>,
    pub output: mpsc::Sender<MsgOut>,
    pub request_queue_capacity: usize,
}

impl TaskClient {
    pub async fn run(mut self) -> Result<(), Error> {
        let request_cob_id: Id =
            StandardId::new(self.node_id.raw() as u16 + COB_ID_SDO_CLIENT_TO_SERVER_BASE)
                .ok_or(Error::InvalidCobId)?
                .into();

        let response_cob_id: Id =
            StandardId::new(self.node_id.raw() as u16 + COB_ID_SDO_SERVER_TO_CLIENT_BASE)
                .ok_or(Error::InvalidCobId)?
                .into();

        let task_name = format!("{} 0x{:X}", TASK_NAME, self.node_id.raw());

        // SDO клиент
        let mut client = SdoClient::new(request_cob_id, response_cob_id);

        // Очередь запросов
        let mut queue = RequestQueue::new(self.request_queue_capacity, &task_name);

        // Состояние
        let mut state = State::Wait;

        while let Some(msg) = self.input.recv().await {
            match msg {
                IntMsg::FrameFromBus { data } => {
                    process_frame_from_bus(
                        &mut state,
                        data,
                        &mut client,
                        &task_name,
                        &self.output,
                        self.node_id,
                    )?;
                }

                IntMsg::SdoRead {
                    index,
                    subindex,
                    datatype,
                } => process_sdo_read(&mut queue, index, subindex, datatype),

                IntMsg::SdoWrite {
                    index,
                    subindex,
                    value,
                } => {
                    process_sdo_write(&mut queue, index, subindex, value);
                }

                IntMsg::Timeout => process_timeout(&mut state, &task_name),
            }

            create_next_request(
                &mut state,
                &mut queue,
                &mut client,
                &self.output,
                &task_name,
            )?;
        }

        Err(Error::TaskEnded {
            description: task_name,
        })
    }
}

/// Обработка кадров из шины
fn process_frame_from_bus(
    state: &mut State,
    data: Vec<u8>,
    client: &mut SdoClient,
    task_name: &str,
    output: &mpsc::Sender<MsgOut>,
    node_id: NodeId,
) -> Result<(), Error> {
    // TODO: Проверка, что кадр для этого клиента
    let data: Result<[u8; 8], _> = data.try_into();
    let Ok(data) = data else {
        warn!("Длина CAN-фрейма не совпадает");
        return Ok(());
    };

    let event = client.on_response(&data);
    match event {
        SdoEvent::Send(data) => {
            // Транзакция продолжается. Отправка кадра в CAN, состояние не меняется
            let message = MsgOut::FrameToBus {
                cob_id: client.request_cob_id(),
                data: data.to_vec(),
            };
            output.try_send_and_check(message, task_name)?;
        }
        SdoEvent::Complete(value) => {
            // Транзакция завершена. При операции чтения возвращается прочитанное значение.
            // Переходим в состояние State::Wait
            if let Some(value) = value
                && let (index, subindex) = match state {
                    State::Wait => {
                        warn!("Транзация завершена, но состояние клиента было Wait");
                        return Ok(());
                    }
                    State::Request { index, subindex } => (*index, *subindex),
                    State::RequestMaybeTimeout { index, subindex } => (*index, *subindex),
                }
            {
                let message = MsgOut::SdoClientReadResponse {
                    node_id: node_id.raw(),
                    index,
                    subindex,
                    value,
                };
                output.try_send_and_check(message, task_name)?;
            }
            *state = State::Wait;
        }
        SdoEvent::Aborted(err) => {
            // Транзация завершена. Переходим в состояние State::Wait
            warn!("Transaction aborted: {err}");
            *state = State::Wait;
        }
    }

    Ok(())
}

/// Добавляем запрос на чтение в очередь
fn process_sdo_read(queue: &mut RequestQueue, index: u16, subindex: u8, datatype: DataType) {
    queue.push(RequestQueueItem::SdoRead {
        index,
        subindex,
        datatype,
    });
}

/// Добавляем запрос на запись в очередь
fn process_sdo_write(queue: &mut RequestQueue, index: u16, subindex: u8, value: Value) {
    queue.push(RequestQueueItem::SdoWrite {
        index,
        subindex,
        value,
    });
}

/// Обработка периодеческого сообщения о таймауте
fn process_timeout(state: &mut State, task_name: &str) {
    match state {
        State::Wait => {
            // В состоянии ожидания ничего не меняем
        }

        State::Request { index, subindex } => {
            // В состоянии запроса первый таймаут пропускаем, и переходим в состояние
            // State::RequestMaybeTimeout
            *state = State::RequestMaybeTimeout {
                index: *index,
                subindex: *subindex,
            }
        }

        State::RequestMaybeTimeout { .. } => {
            // Второй таймаут - завершаем транзакцию
            warn!("Timeout: {}", task_name);
            *state = State::Wait;
            // TODO: возможно, разослать abort
        }
    }
}

/// Создаём новый запрос
fn create_next_request(
    state: &mut State,
    queue: &mut RequestQueue,
    client: &mut SdoClient,
    output: &mpsc::Sender<MsgOut>,
    task_name: &str,
) -> Result<(), Error> {
    if !matches!(state, State::Wait) {
        return Ok(());
    }

    let new_request = queue.pop();
    let Some(new_request) = new_request else {
        return Ok(());
    };

    *state = State::Request {
        index: new_request.index(),
        subindex: new_request.subindex(),
    };

    match new_request {
        RequestQueueItem::SdoRead {
            index,
            subindex,
            datatype,
        } => {
            let data: [u8; 8] = client.read(crate::Address { index, subindex }, datatype);
            let message = MsgOut::FrameToBus {
                cob_id: client.request_cob_id(),
                data: data.to_vec(),
            };
            output.try_send_and_check(message, task_name)?;
        }
        RequestQueueItem::SdoWrite {
            index,
            subindex,
            value,
        } => {
            let data: [u8; 8] = client.write(crate::Address { index, subindex }, value);
            let message = MsgOut::FrameToBus {
                cob_id: client.request_cob_id(),
                data: data.to_vec(),
            };
            output.try_send_and_check(message, task_name)?;
        }
    }

    Ok(())
}

enum State {
    Wait,
    Request { index: u16, subindex: u8 },
    RequestMaybeTimeout { index: u16, subindex: u8 },
}

enum RequestQueueItem {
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
}

impl RequestQueueItem {
    pub fn index(&self) -> u16 {
        match self {
            RequestQueueItem::SdoRead { index, .. } => *index,
            RequestQueueItem::SdoWrite { index, .. } => *index,
        }
    }
    pub fn subindex(&self) -> u8 {
        match self {
            RequestQueueItem::SdoRead { subindex, .. } => *subindex,
            RequestQueueItem::SdoWrite { subindex, .. } => *subindex,
        }
    }
}

struct RequestQueue {
    queue: VecDeque<RequestQueueItem>,
    capacity: usize,
    task_name: String,
}

impl RequestQueue {
    pub fn new(capacity: usize, task_name: &str) -> Self {
        Self {
            queue: VecDeque::with_capacity(capacity),
            capacity,
            task_name: task_name.to_string(),
        }
    }

    pub fn push(&mut self, value: RequestQueueItem) {
        if self.queue.len() >= self.capacity {
            warn!("Request queue full in task {}", self.task_name);
            self.queue.pop_front();
        }

        self.queue.push_back(value);
    }

    pub fn pop(&mut self) -> Option<RequestQueueItem> {
        self.queue.pop_front()
    }
}
