use std::time::{SystemTime, UNIX_EPOCH};

use cadroue_infrastructure::timekeeper::contract::{TimekeeperReading, TimekeeperWorldPort};

const TIMEKEEPER_ZONE_ABSENCE: u32 = 0;
const TIMEKEEPER_ZONE_STANDARD: u32 = 1;
const TIMEKEEPER_ZONE_DAYLIGHT: u32 = 2;

#[repr(C)]
struct TimekeeperSystemDate {
    timekeeper_year: u16,
    timekeeper_month: u16,
    timekeeper_weekday: u16,
    timekeeper_day: u16,
    timekeeper_hour: u16,
    timekeeper_minute: u16,
    timekeeper_seconds: u16,
    timekeeper_millisecond: u16,
}

#[repr(C)]
struct TimekeeperZoneInfo {
    timekeeper_bias: i32,
    timekeeper_standard_name: [u16; 32],
    timekeeper_standard_date: TimekeeperSystemDate,
    timekeeper_standard_bias: i32,
    timekeeper_daylight_name: [u16; 32],
    timekeeper_daylight_date: TimekeeperSystemDate,
    timekeeper_daylight_bias: i32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetTickCount64() -> u64;
    fn GetTimeZoneInformation(timekeeper_zone: *mut TimekeeperZoneInfo) -> u32;
}

pub struct TimekeeperEntrance;

impl TimekeeperWorldPort for TimekeeperEntrance {
    fn timekeeper_moment_read(&self) -> Option<TimekeeperReading> {
        let timekeeper_utc_stamp = match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(timekeeper_duration) => i64::try_from(timekeeper_duration.as_secs()).ok()?,
            Err(timekeeper_offset_fault) => {
                i64::try_from(timekeeper_offset_fault.duration().as_secs())
                    .ok()?
                    .checked_neg()?
            }
        };
        Some(TimekeeperReading {
            timekeeper_utc_stamp,
            timekeeper_local_offset: timekeeper_offset_read()?,
        })
    }

    fn timekeeper_monotonic_read(&self) -> u64 {
        unsafe { GetTickCount64() }
    }
}

fn timekeeper_offset_read() -> Option<i16> {
    let mut timekeeper_zone = std::mem::MaybeUninit::<TimekeeperZoneInfo>::zeroed();
    let timekeeper_kind = unsafe { GetTimeZoneInformation(timekeeper_zone.as_mut_ptr()) };
    let timekeeper_info = unsafe { timekeeper_zone.assume_init() };
    let timekeeper_extra_bias = match timekeeper_kind {
        TIMEKEEPER_ZONE_ABSENCE => 0,
        TIMEKEEPER_ZONE_STANDARD => timekeeper_info.timekeeper_standard_bias,
        TIMEKEEPER_ZONE_DAYLIGHT => timekeeper_info.timekeeper_daylight_bias,
        _ => return None,
    };
    let timekeeper_total_bias = timekeeper_info
        .timekeeper_bias
        .checked_add(timekeeper_extra_bias)?;
    i16::try_from(timekeeper_total_bias.checked_neg()?).ok()
}
