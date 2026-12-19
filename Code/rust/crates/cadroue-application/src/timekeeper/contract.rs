#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TimekeeperMoment {
    pub timekeeper_moment_ticks: i64,
    pub timekeeper_moment_offset: i16,
}

pub trait TimekeeperContract {
    fn timekeeper_moment_read(&self) -> Option<TimekeeperMoment>;

    fn timekeeper_monotonic_read(&self) -> u64;
}
