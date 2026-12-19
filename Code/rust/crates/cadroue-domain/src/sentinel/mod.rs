pub mod contract;

use crate::sentinel::contract::SentinelContract;

pub struct SentinelEntrance;

impl SentinelContract for SentinelEntrance {
    fn sentinel_owner_check(sentinel_pid: i32) -> bool {
        sentinel_pid > 0
    }
}
