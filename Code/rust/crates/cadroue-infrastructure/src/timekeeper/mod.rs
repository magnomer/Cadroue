pub mod contract;

use alloc::sync::Arc;

use cadroue_domain::timekeeper::contract::{TimekeeperMoment, TimekeeperPort};

use crate::timekeeper::contract::{TimekeeperContract, TimekeeperWorldPort};

pub struct TimekeeperEntrance {
    timekeeper_entrance_world: Arc<dyn TimekeeperWorldPort>,
}

impl TimekeeperContract for TimekeeperEntrance {
    fn timekeeper_entrance_create(timekeeper_world: Arc<dyn TimekeeperWorldPort>) -> Self {
        TimekeeperEntrance {
            timekeeper_entrance_world: timekeeper_world,
        }
    }
}

impl TimekeeperPort for TimekeeperEntrance {
    fn timekeeper_moment_read(&self) -> Option<TimekeeperMoment> {
        self.timekeeper_entrance_world
            .timekeeper_moment_read()
            .map(|timekeeper_reading| TimekeeperMoment {
                timekeeper_utc_stamp: timekeeper_reading.timekeeper_utc_stamp,
                timekeeper_local_offset: timekeeper_reading.timekeeper_local_offset,
            })
    }

    fn timekeeper_monotonic_read(&self) -> u64 {
        self.timekeeper_entrance_world.timekeeper_monotonic_read()
    }
}
