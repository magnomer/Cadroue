pub trait SentinelProbePort: Send + Sync {
    fn sentinel_pid_check(&self, sentinel_pid: i32) -> bool;

    fn sentinel_current_read(&self) -> i32;

    fn sentinel_instance_read(&self) -> Option<SentinelIdentity>;

    fn sentinel_instance_check(&self, sentinel_identity: SentinelIdentity) -> SentinelEvidence;
}

pub trait SentinelContract {
    fn sentinel_owner_check(sentinel_pid: i32) -> bool;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SentinelIdentity {
    pub sentinel_pid: i32,
    pub sentinel_creation: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SentinelEvidence {
    SentinelPresence,
    SentinelAbsence,
    SentinelUncertainty,
}
