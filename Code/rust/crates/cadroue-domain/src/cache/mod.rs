pub mod contract;

use alloc::string::String;

use crate::cache::contract::{CacheContract, CacheFailure, CacheStamp};

pub struct CacheEntrance;

impl CacheContract for CacheEntrance {
    fn cache_path_check(cache_path: &str) -> Result<(), CacheFailure> {
        if cache_path.trim().is_empty() {
            return Err(CacheFailure::CachePathFailure(String::from(
                "cache path is empty",
            )));
        }
        if cache_path.contains('\0') {
            return Err(CacheFailure::CachePathFailure(String::from(
                "cache path contains a null byte",
            )));
        }
        Ok(())
    }

    fn cache_stamp_check(cache_stamp: &CacheStamp) -> bool {
        Self::cache_path_check(&cache_stamp.cache_stamp_path).is_ok()
    }
}
