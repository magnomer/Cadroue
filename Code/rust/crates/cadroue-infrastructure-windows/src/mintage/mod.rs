use std::ffi::c_void;

use cadroue_infrastructure::mintage::contract::MintageWorldPort;

const MINTAGE_SYSTEM_FLAG: u32 = 0x0000_0002;

#[link(name = "bcrypt")]
unsafe extern "system" {
    fn BCryptGenRandom(
        mintage_algorithm: *mut c_void,
        mintage_buffer: *mut u8,
        mintage_length: u32,
        mintage_flags: u32,
    ) -> i32;
}

pub struct MintageEntrance;

impl MintageWorldPort for MintageEntrance {
    fn mintage_bytes_read(&self) -> Result<[u8; 16], String> {
        let mut mintage_bytes = [0u8; 16];
        let mintage_status = unsafe {
            BCryptGenRandom(
                std::ptr::null_mut(),
                mintage_bytes.as_mut_ptr(),
                16,
                MINTAGE_SYSTEM_FLAG,
            )
        };
        if mintage_status < 0 {
            return Err(format!(
                "BCryptGenRandom failed with status 0x{:08x}",
                mintage_status as u32
            ));
        }
        Ok(mintage_bytes)
    }
}
