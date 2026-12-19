use alloc::sync::Arc;
use core::num::NonZeroU64;

pub trait SentinelWorldPort: Send + Sync {
    fn sentinel_pid_check(&self, sentinel_pid: u32) -> bool;

    fn sentinel_current_read(&self) -> Option<u32>;

    fn sentinel_observation_read(&self, sentinel_pid: u32) -> SentinelObservation;
}

pub trait SentinelContract: Sized {
    fn sentinel_entrance_create(sentinel_world: Arc<dyn SentinelWorldPort>) -> Self;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SentinelObservation {
    SentinelPresence(NonZeroU64),
    SentinelAbsence,
    SentinelUncertainty,
}
