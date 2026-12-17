use std::sync::Arc;

use bitvec::{order::Msb0, view::BitView};
use tokio::sync::{Mutex, Notify, mpsc};
use tracing::trace;

use crate::objects::{ObjectDictionary, TpdoCommunication, TpdoMapping, TpdoTransmissionType};
use crate::tasks::try_send_and_check::TrySendAndCheck;
use crate::{Error, MsgOut};

use super::int_msg::IntMsg;

const TASK_NAME: &str = "TpdoProducer/Main";

pub struct TaskMain {
    pub input: mpsc::Receiver<IntMsg>,
    pub output: mpsc::Sender<MsgOut>,
    pub output_internal: mpsc::Sender<IntMsg>,
    pub od: Arc<Mutex<ObjectDictionary>>,
    pub config: TpdoCommunication,
    pub mapping: TpdoMapping,
    pub timer_reset: Arc<Notify>,
}

impl TaskMain {
    pub async fn run(mut self) -> Result<(), Error> {
        let mut data_prev: Vec<u8> = {
            let od = self.od.lock().await;
            pack_tpdo(&self.mapping, &od)?
        };
        let mut data_for_send: Option<Vec<u8>> = None;

        let node_id = self.od.lock().await.node_id;
        let id = self.config.get_cob_id_for_node(node_id)?;

        let mut state = match self.config.transmission_type {
            TpdoTransmissionType::SyncronousAcyclic => State::SyncAcyclicWaitEvent,
            TpdoTransmissionType::Syncronous(max_counter) => State::SyncWait {
                max_counter,
                current_counter: max_counter,
            },
            TpdoTransmissionType::EventDrivenManufacturer
            | TpdoTransmissionType::EventDrivenProfile => State::ProfileSend,
            TpdoTransmissionType::Reserved => {
                let error = Error::TaskEnded {
                    description: "Unsupported TpdoTransmissionType".into(),
                };
                return Err(error);
            }
        };

        while let Some(msg) = self.input.recv().await {
            process_int_msg(
                msg,
                &mut data_prev,
                &mut data_for_send,
                &mut state,
                self.od.clone(),
                &self.mapping,
            )
            .await?;

            state = match state {
                State::SyncAcyclicSend => {
                    let data = match data_for_send.take() {
                        Some(data) => {
                            data_prev = data.clone();
                            data
                        }
                        None => data_prev.clone(),
                    };
                    let message = MsgOut::FrameToBus { cob_id: id, data };
                    self.output.try_send_and_check(message, TASK_NAME)?;

                    trace!("reset timers");
                    self.timer_reset.notify_waiters();

                    State::SyncAcyclicWaitInhibit
                }
                State::SyncAcyclicWaitInhibit => State::SyncAcyclicWaitInhibit,
                State::SyncAcyclicWaitEvent => {
                    if data_for_send.is_some() {
                        self.output_internal
                            .try_send_and_check(IntMsg::SendInEventTimer, TASK_NAME)?;
                        State::SyncAcyclicSend
                    } else {
                        State::SyncAcyclicWaitEvent
                    }
                }
                State::SyncAcyclicSendWaitSync => State::SyncAcyclicSendWaitSync,

                State::SyncSend { max_counter } => {
                    let data = match data_for_send.take() {
                        Some(data) => {
                            data_prev = data.clone();
                            data
                        }
                        None => data_prev.clone(),
                    };
                    let message = MsgOut::FrameToBus { cob_id: id, data };
                    self.output.try_send_and_check(message, TASK_NAME)?;

                    State::SyncWait {
                        max_counter,
                        current_counter: max_counter,
                    }
                }
                State::SyncWait {
                    max_counter,
                    current_counter,
                } => State::SyncWait {
                    max_counter,
                    current_counter,
                },
                State::ProfileSend => {
                    let data = match data_for_send.take() {
                        Some(data) => {
                            data_prev = data.clone();
                            data
                        }
                        None => data_prev.clone(),
                    };

                    let message = MsgOut::FrameToBus { cob_id: id, data };
                    self.output.try_send_and_check(message, TASK_NAME)?;

                    trace!("reset timers");
                    self.timer_reset.notify_waiters();

                    State::ProfileWaitInhibit
                }
                State::ProfileWaitInhibit => State::ProfileWaitInhibit,
                State::ProfileWaitEvent => {
                    if data_for_send.is_some() {
                        self.output_internal
                            .try_send_and_check(IntMsg::SendInEventTimer, TASK_NAME)?;
                        State::ProfileSend
                    } else {
                        State::ProfileWaitEvent
                    }
                }
            };
        }

        Err(Error::TaskEnd("TpdoProducer/Main"))
    }
}

/// Обработка сообщений IntMsg
async fn process_int_msg(
    msg: IntMsg,
    data_prev: &mut Vec<u8>,
    data_for_send: &mut Option<Vec<u8>>,
    state: &mut State,
    od: Arc<Mutex<ObjectDictionary>>,
    mapping: &TpdoMapping,
) -> Result<(), Error> {
    match msg {
        IntMsg::Sync(sync_counter) => {
            *state = match *state {
                State::SyncAcyclicWaitEvent => {
                    if data_for_send.is_some() {
                        State::SyncAcyclicSend
                    } else {
                        State::SyncAcyclicWaitEvent
                    }
                }

                State::SyncAcyclicSendWaitSync => State::SyncAcyclicSend,

                State::SyncWait {
                    max_counter,
                    current_counter,
                } => {
                    let sync_counter_resetted = if let Some(sync_counter) = sync_counter {
                        sync_counter == 1
                    } else {
                        false
                    };
                    let current_counter = current_counter.saturating_sub(1);
                    if current_counter == 0 || sync_counter_resetted {
                        State::SyncSend { max_counter }
                    } else {
                        State::SyncWait {
                            max_counter,
                            current_counter,
                        }
                    }
                }

                _ => *state,
            }
        }

        IntMsg::OdChanged => {
            let data = {
                let od = od.lock().await;
                pack_tpdo(mapping, &od)?
            };
            if data != *data_prev {
                *data_prev = data.clone();
                *data_for_send = Some(data);
            }
        }

        IntMsg::InhibitTimer => {
            *state = match *state {
                State::SyncAcyclicWaitInhibit => State::SyncAcyclicWaitEvent,
                State::ProfileWaitInhibit => State::ProfileWaitEvent,
                _ => *state,
            }
        }

        IntMsg::EventTimer => {
            *state = match *state {
                State::SyncAcyclicWaitEvent => State::SyncAcyclicSendWaitSync,
                State::ProfileWaitEvent => State::ProfileSend,
                _ => *state,
            }
        }

        IntMsg::SendInEventTimer => (),
    };

    Ok(())
}

fn pack_tpdo(mapping: &TpdoMapping, od: &ObjectDictionary) -> Result<Vec<u8>, Error> {
    let len_bits: usize = mapping.items.iter().map(|i| i.length as usize).sum();
    let len_bytes = len_bits.div_ceil(8);

    let mut data = vec![0u8; len_bytes];
    let bits = data.view_bits_mut::<Msb0>();
    let mut offset = 0;
    for item in &mapping.items {
        let width = item.length as usize;
        let value = od.read(item.index, item.subindex)?;
        if value.data_type().is_variable() || value.bit_size() != width {
            return Err(Error::TypeMismatch);
        }

        value.encode(bits, offset)?;
        offset += width;
    }
    Ok(data)
}

#[derive(Clone, Copy)]
enum State {
    SyncAcyclicSend,
    SyncAcyclicWaitInhibit,
    SyncAcyclicWaitEvent,
    SyncAcyclicSendWaitSync,
    SyncSend {
        max_counter: u8,
    },
    SyncWait {
        max_counter: u8,
        current_counter: u8,
    },
    ProfileSend,
    ProfileWaitInhibit,
    ProfileWaitEvent,
}
