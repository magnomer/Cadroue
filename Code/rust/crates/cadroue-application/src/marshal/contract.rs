use alloc::sync::Arc;
use alloc::vec::Vec;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MarshalToken(pub(super) u64);

#[derive(Debug, PartialEq, Eq)]
pub enum MarshalAnswer<Item> {
    MarshalAnswerValue(Item),
    MarshalAnswerCancellation,
    MarshalAnswerPanic,
}

pub type MarshalWake<Item> = Arc<dyn Fn(MarshalToken, MarshalAnswer<Item>) + Send + Sync + 'static>;

pub trait MarshalContract {
    fn marshal_task_cancel(&self, marshal_token: MarshalToken) -> MarshalStatus;
    fn marshal_task_clear(&self, marshal_token: MarshalToken) -> MarshalStatus;
    fn marshal_drain_run(
        &self,
        marshal_token_list: &[MarshalToken],
        marshal_timeout: u64,
    ) -> Vec<MarshalStatus>;
}
