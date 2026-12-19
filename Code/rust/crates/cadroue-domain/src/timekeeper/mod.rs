pub mod contract;

use crate::timekeeper::contract::{TimekeeperContract, TimekeeperMoment};
use crate::waybill::contract::WaybillMoment;

const TIMEKEEPER_EPOCH: i64 = 621_355_968_000_000_000;
const TIMEKEEPER_LIMIT: i64 = 3_155_378_975_999_999_999;

pub struct TimekeeperEntrance;

impl TimekeeperContract for TimekeeperEntrance {
    fn timekeeper_moment_convert(timekeeper_moment: TimekeeperMoment) -> Option<WaybillMoment> {
        let timekeeper_offset = timekeeper_moment.timekeeper_local_offset;
        if !(-720..=840).contains(&timekeeper_offset) {
            return None;
        }
        let timekeeper_instant = timekeeper_moment
            .timekeeper_utc_stamp
            .checked_mul(10_000_000)?
            .checked_add(TIMEKEEPER_EPOCH)?;
        let timekeeper_ticks = timekeeper_instant
            .checked_add(i64::from(timekeeper_offset).checked_mul(600_000_000)?)?;
        if !(0..=TIMEKEEPER_LIMIT).contains(&timekeeper_instant)
            || !(0..=TIMEKEEPER_LIMIT).contains(&timekeeper_ticks)
        {
            return None;
        }
        Some(WaybillMoment {
            waybill_moment_ticks: timekeeper_ticks,
            waybill_moment_offset: timekeeper_offset,
        })
    }
}
