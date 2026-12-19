use alloc::sync::Arc;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TimekeeperReading {
    pub timekeeper_utc_stamp: i64,
    pub timekeeper_local_offset: i16,
}

pub trait TimekeeperWorldPort: Send + Sync {
    fn timekeeper_moment_read(&self) -> Option<TimekeeperReading>;

    fn timekeeper_monotonic_read(&self) -> u64;
}

pub trait TimekeeperContract: Sized {
    fn timekeeper_entrance_create(timekeeper_world: Arc<dyn TimekeeperWorldPort>) -> Self;
}
