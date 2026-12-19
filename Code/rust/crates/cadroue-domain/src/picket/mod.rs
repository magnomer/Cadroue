pub mod contract;

use crate::picket::contract::PicketContract;

pub struct PicketEntrance;

impl PicketContract for PicketEntrance {
    fn picket_interval_check(picket_interval: u64) -> bool {
        picket_interval > 0
    }
}
