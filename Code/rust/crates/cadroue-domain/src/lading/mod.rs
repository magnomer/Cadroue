pub mod contract;

use alloc::string::String;

use crate::lading::contract::LadingContract;

pub struct LadingEntrance;

impl LadingContract for LadingEntrance {
    fn lading_path_check(lading_path: &str) -> Result<(), String> {
        if lading_path.trim().is_empty() {
            return Err(String::from("lading path is empty"));
        }
        if lading_path.contains('\0') {
            return Err(String::from("lading path contains a null byte"));
        }
        Ok(())
    }
}
