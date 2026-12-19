pub mod contract;

use alloc::sync::Arc;

use cadroue_domain::supply::DomainSupply;
use cadroue_domain::timekeeper::{
    TimekeeperEntrance as TimekeeperDomain, contract::TimekeeperContract as _,
};

use self::contract::{TimekeeperContract, TimekeeperMoment};

#[derive(Clone)]
pub struct TimekeeperEntrance {
    timekeeper_entrance_supply: Arc<DomainSupply>,
}

impl TimekeeperEntrance {
    pub(crate) fn timekeeper_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        TimekeeperEntrance {
            timekeeper_entrance_supply: domain_supply,
        }
    }
}

impl TimekeeperContract for TimekeeperEntrance {
    fn timekeeper_moment_read(&self) -> Option<TimekeeperMoment> {
        let timekeeper_reading = self
            .timekeeper_entrance_supply
            .timekeeper_port
            .timekeeper_moment_read()?;
        let timekeeper_moment = TimekeeperDomain::timekeeper_moment_convert(timekeeper_reading)?;
        Some(TimekeeperMoment {
            timekeeper_moment_ticks: timekeeper_moment.waybill_moment_ticks,
            timekeeper_moment_offset: timekeeper_moment.waybill_moment_offset,
        })
    }

    fn timekeeper_monotonic_read(&self) -> u64 {
        self.timekeeper_entrance_supply
            .timekeeper_port
            .timekeeper_monotonic_read()
    }
}
