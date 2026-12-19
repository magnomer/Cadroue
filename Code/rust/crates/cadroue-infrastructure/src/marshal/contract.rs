use alloc::vec::Vec;
use alloc::{boxed::Box, string::String, sync::Arc};
use core::sync::atomic::AtomicBool;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarshalStatus {
    MarshalActivity,
    MarshalSignal,
    MarshalCompletion,
    MarshalCancellation,
    MarshalPanic,
    MarshalAbsence,
    MarshalTimeout,
}

pub type MarshalWake = Box<dyn FnOnce(u64) + Send + 'static>;
pub type MarshalJob = Box<dyn FnOnce() -> Option<MarshalWake> + Send + 'static>;
pub type MarshalNotice = Box<dyn FnOnce(u64, MarshalStatus) + Send + 'static>;

pub trait MarshalWorldPort: Send + Sync {
    fn marshal_task_start(
        &self,
        marshal_cancellation: Arc<AtomicBool>,
        marshal_job: MarshalJob,
        marshal_notice: Option<MarshalNotice>,
    ) -> Result<u64, String>;
    fn marshal_task_cancel(&self, marshal_token: u64) -> MarshalStatus;
    fn marshal_task_clear(&self, marshal_token: u64) -> MarshalStatus;
    fn marshal_drain_run(
        &self,
        marshal_token_list: &[u64],
        marshal_timeout: u64,
    ) -> Vec<MarshalStatus>;
}

pub trait MarshalContract: Send + Sync {
    fn marshal_entrance_create(marshal_world: Arc<dyn MarshalWorldPort>) -> Self
    where
        Self: Sized;
}
