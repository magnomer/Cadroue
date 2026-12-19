use crate::waybill::contract::WaybillMoment;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TimekeeperMoment {
    pub timekeeper_utc_stamp: i64,
    pub timekeeper_local_offset: i16,
}

pub trait TimekeeperPort: Send + Sync {
    fn timekeeper_moment_read(&self) -> Option<TimekeeperMoment>;

    fn timekeeper_monotonic_read(&self) -> u64;
}

pub trait TimekeeperContract {
    fn timekeeper_moment_convert(timekeeper_moment: TimekeeperMoment) -> Option<WaybillMoment>;
}
