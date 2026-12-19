pub mod contract;

use alloc::string::String;

use crate::spoor::contract::SpoorContract;

pub struct SpoorEntrance;

impl SpoorContract for SpoorEntrance {
    fn spoor_summary_check(spoor_summary: &str) -> Result<(), String> {
        if spoor_summary.trim().is_empty() {
            return Err(String::from("spoor summary is empty"));
        }
        if spoor_summary.contains('\0') {
            return Err(String::from("spoor summary contains a null byte"));
        }
        Ok(())
    }
}
