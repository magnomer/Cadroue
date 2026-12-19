pub mod contract;

use alloc::{boxed::Box, string::String, sync::Arc, vec::Vec};
use core::sync::atomic::AtomicBool;

use cadroue_domain::marshal::contract::{MarshalJob, MarshalNotice, MarshalPort, MarshalStatus};

use crate::marshal::contract::{
    MarshalContract, MarshalNotice as MarshalWorldNotice, MarshalStatus as MarshalWorldStatus,
    MarshalWorldPort,
};

pub struct MarshalEntrance {
    marshal_entrance_world: Arc<dyn MarshalWorldPort>,
}

impl MarshalContract for MarshalEntrance {
    fn marshal_entrance_create(marshal_world: Arc<dyn MarshalWorldPort>) -> Self {
        MarshalEntrance {
            marshal_entrance_world: marshal_world,
        }
    }
}

impl MarshalPort for MarshalEntrance {
    fn marshal_task_start(
        &self,
        marshal_cancellation: Arc<AtomicBool>,
        marshal_job: MarshalJob,
        marshal_notice: Option<MarshalNotice>,
    ) -> Result<u64, String> {
        let marshal_world_notice: Option<MarshalWorldNotice> =
            marshal_notice.map(|marshal_notice| {
                Box::new(
                    move |marshal_token: u64, marshal_status: MarshalWorldStatus| {
                        marshal_notice(marshal_token, marshal_status_convert(marshal_status));
                    },
                ) as MarshalWorldNotice
            });
        self.marshal_entrance_world.marshal_task_start(
            marshal_cancellation,
            marshal_job,
            marshal_world_notice,
        )
    }

    fn marshal_task_clear(&self, marshal_token: u64) -> MarshalStatus {
        marshal_status_convert(
            self.marshal_entrance_world
                .marshal_task_clear(marshal_token),
        )
    }

    fn marshal_task_cancel(&self, marshal_token: u64) -> MarshalStatus {
        marshal_status_convert(
            self.marshal_entrance_world
                .marshal_task_cancel(marshal_token),
        )
    }

    fn marshal_drain_run(
        &self,
        marshal_token_list: &[u64],
        marshal_timeout: u64,
    ) -> Vec<MarshalStatus> {
        self.marshal_entrance_world
            .marshal_drain_run(marshal_token_list, marshal_timeout)
            .into_iter()
            .map(marshal_status_convert)
            .collect()
    }
}

fn marshal_status_convert(marshal_status: MarshalWorldStatus) -> MarshalStatus {
    match marshal_status {
        MarshalWorldStatus::MarshalActivity => MarshalStatus::MarshalActivity,
        MarshalWorldStatus::MarshalSignal => MarshalStatus::MarshalSignal,
        MarshalWorldStatus::MarshalCompletion => MarshalStatus::MarshalCompletion,
        MarshalWorldStatus::MarshalCancellation => MarshalStatus::MarshalCancellation,
        MarshalWorldStatus::MarshalPanic => MarshalStatus::MarshalPanic,
        MarshalWorldStatus::MarshalAbsence => MarshalStatus::MarshalAbsence,
        MarshalWorldStatus::MarshalTimeout => MarshalStatus::MarshalTimeout,
    }
}
