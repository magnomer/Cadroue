use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use cadroue_infrastructure::marshal::contract::{
    MarshalJob, MarshalNotice, MarshalStatus, MarshalWorldPort,
};

struct MarshalSlotState {
    marshal_slot_status: MarshalStatus,
    marshal_slot_delivery: bool,
    marshal_slot_worker: Option<std::thread::ThreadId>,
}

struct MarshalTaskSlot {
    marshal_cancellation: Arc<AtomicBool>,
    marshal_completion: Mutex<MarshalSlotState>,
    marshal_notifier: Condvar,
}

static MARSHAL_REGISTRY: Mutex<BTreeMap<u64, Arc<MarshalTaskSlot>>> = Mutex::new(BTreeMap::new());
static MARSHAL_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub struct MarshalEntrance;

fn marshal_slot_cancel(marshal_token: u64) -> MarshalStatus {
    let marshal_slot = MARSHAL_REGISTRY
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&marshal_token)
        .cloned();
    let Some(marshal_slot) = marshal_slot else {
        return MarshalStatus::MarshalAbsence;
    };
    let mut marshal_completion = marshal_slot
        .marshal_completion
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    if marshal_completion.marshal_slot_status == MarshalStatus::MarshalActivity {
        marshal_slot
            .marshal_cancellation
            .store(true, Ordering::SeqCst);
        marshal_completion.marshal_slot_status = MarshalStatus::MarshalSignal;
    }
    marshal_completion.marshal_slot_status
}

fn marshal_slot_clear(marshal_token: u64) -> MarshalStatus {
    let marshal_slot = MARSHAL_REGISTRY
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&marshal_token)
        .cloned();
    let Some(marshal_slot) = marshal_slot else {
        return MarshalStatus::MarshalAbsence;
    };
    let marshal_current_thread = std::thread::current().id();
    let (marshal_status, marshal_delivery, marshal_self_thread) = {
        let marshal_completion = marshal_slot
            .marshal_completion
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        (
            marshal_completion.marshal_slot_status,
            marshal_completion.marshal_slot_delivery,
            marshal_completion.marshal_slot_worker == Some(marshal_current_thread),
        )
    };
    if matches!(
        marshal_status,
        MarshalStatus::MarshalCompletion
            | MarshalStatus::MarshalCancellation
            | MarshalStatus::MarshalPanic
    ) && (marshal_delivery || marshal_self_thread)
        && MARSHAL_REGISTRY
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&marshal_token)
            .is_none()
    {
        return MarshalStatus::MarshalAbsence;
    }
    marshal_status
}

fn marshal_slot_wait(marshal_token_list: &[u64], marshal_timeout: u64) -> Vec<MarshalStatus> {
    let marshal_clock = std::time::Instant::now();
    let marshal_duration = Duration::from_millis(marshal_timeout);
    let marshal_current_thread = std::thread::current().id();
    let marshal_task_list: Vec<_> = {
        let marshal_table = MARSHAL_REGISTRY
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        marshal_token_list
            .iter()
            .map(|marshal_token| marshal_table.get(marshal_token).cloned())
            .collect()
    };
    let mut marshal_status_list = Vec::with_capacity(marshal_task_list.len());
    for marshal_slot in marshal_task_list {
        let Some(marshal_slot) = marshal_slot else {
            marshal_status_list.push(MarshalStatus::MarshalAbsence);
            continue;
        };
        let mut marshal_completion = marshal_slot
            .marshal_completion
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        loop {
            let marshal_self_thread =
                marshal_completion.marshal_slot_worker == Some(marshal_current_thread);
            if marshal_self_thread {
                break;
            }
            let marshal_pending_flag = matches!(
                marshal_completion.marshal_slot_status,
                MarshalStatus::MarshalActivity | MarshalStatus::MarshalSignal
            ) || !marshal_completion.marshal_slot_delivery;
            if !marshal_pending_flag {
                break;
            }
            let marshal_timeout_duration = marshal_duration.saturating_sub(marshal_clock.elapsed());
            if marshal_timeout_duration.is_zero() {
                break;
            }
            marshal_completion = marshal_slot
                .marshal_notifier
                .wait_timeout(marshal_completion, marshal_timeout_duration)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        let marshal_self_thread =
            marshal_completion.marshal_slot_worker == Some(marshal_current_thread);
        let marshal_status = match marshal_completion.marshal_slot_status {
            MarshalStatus::MarshalActivity | MarshalStatus::MarshalSignal => {
                MarshalStatus::MarshalTimeout
            }
            _ if !marshal_completion.marshal_slot_delivery && !marshal_self_thread => {
                MarshalStatus::MarshalTimeout
            }
            marshal_status => marshal_status,
        };
        marshal_status_list.push(marshal_status);
    }
    marshal_status_list
}

impl MarshalWorldPort for MarshalEntrance {
    fn marshal_task_start(
        &self,
        marshal_cancellation: Arc<AtomicBool>,
        marshal_job: MarshalJob,
        marshal_notice: Option<MarshalNotice>,
    ) -> Result<u64, String> {
        let marshal_token = MARSHAL_SEQUENCE
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |marshal_value| {
                marshal_value.checked_add(1)
            })
            .map_err(|_| String::from("marshal task identity exhausted"))?
            + 1;
        let marshal_slot = Arc::new(MarshalTaskSlot {
            marshal_cancellation,
            marshal_completion: Mutex::new(MarshalSlotState {
                marshal_slot_status: MarshalStatus::MarshalActivity,
                marshal_slot_delivery: false,
                marshal_slot_worker: None,
            }),
            marshal_notifier: Condvar::new(),
        });
        MARSHAL_REGISTRY
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(marshal_token, Arc::clone(&marshal_slot));
        let marshal_signal = Arc::clone(&marshal_slot);
        let marshal_spawn = std::thread::Builder::new().spawn(move || {
            marshal_signal
                .marshal_completion
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .marshal_slot_worker = Some(std::thread::current().id());
            let marshal_result =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(marshal_job));
            let (marshal_status, marshal_delivery) = match marshal_result {
                Ok(Some(marshal_delivery)) => {
                    (MarshalStatus::MarshalCompletion, Some(marshal_delivery))
                }
                Ok(None) => (MarshalStatus::MarshalCancellation, None),
                Err(_) => (MarshalStatus::MarshalPanic, None),
            };
            let marshal_callback_presence = marshal_delivery.is_some() || marshal_notice.is_some();
            {
                let mut marshal_completion = marshal_signal
                    .marshal_completion
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner);
                marshal_completion.marshal_slot_status = marshal_status;
                if !marshal_callback_presence {
                    marshal_completion.marshal_slot_delivery = true;
                }
            }
            marshal_signal.marshal_notifier.notify_all();
            if let Some(marshal_delivery) = marshal_delivery {
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
                    marshal_delivery(marshal_token);
                }));
            } else if let Some(marshal_notice) = marshal_notice {
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
                    marshal_notice(marshal_token, marshal_status);
                }));
            }
            if marshal_callback_presence {
                marshal_signal
                    .marshal_completion
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .marshal_slot_delivery = true;
                marshal_signal.marshal_notifier.notify_all();
            }
        });
        if let Err(marshal_error) = marshal_spawn {
            MARSHAL_REGISTRY
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .remove(&marshal_token);
            return Err(marshal_error.to_string());
        }
        Ok(marshal_token)
    }

    fn marshal_task_cancel(&self, marshal_token: u64) -> MarshalStatus {
        marshal_slot_cancel(marshal_token)
    }

    fn marshal_task_clear(&self, marshal_token: u64) -> MarshalStatus {
        marshal_slot_clear(marshal_token)
    }

    fn marshal_drain_run(
        &self,
        marshal_token_list: &[u64],
        marshal_timeout: u64,
    ) -> Vec<MarshalStatus> {
        for &marshal_token in marshal_token_list {
            let _ = marshal_slot_cancel(marshal_token);
        }
        let marshal_status_list = marshal_slot_wait(marshal_token_list, marshal_timeout);
        for (&marshal_token, &marshal_status) in
            marshal_token_list.iter().zip(marshal_status_list.iter())
        {
            if matches!(
                marshal_status,
                MarshalStatus::MarshalCompletion
                    | MarshalStatus::MarshalCancellation
                    | MarshalStatus::MarshalPanic
            ) {
                let _ = marshal_slot_clear(marshal_token);
            }
        }
        marshal_status_list
    }
}
