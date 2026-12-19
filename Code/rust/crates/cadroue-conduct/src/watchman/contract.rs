#[repr(C)]
pub struct WatchmanInput {
    pub watchman_kind: u8,
    pub watchman_flag: u8,
    pub watchman_tab: *const [u8; 16],
    pub watchman_stage: *const u16,
    pub watchman_stage_length: usize,
    pub watchman_slot: *const u16,
    pub watchman_slot_length: usize,
    pub watchman_payload: *const u16,
    pub watchman_payload_length: usize,
    pub watchman_values: [f64; 3],
}

#[repr(C)]
pub struct WatchmanFieldSnapshot {
    pub watchman_name_bytes: *const u8,
    pub watchman_name_length: usize,
    pub watchman_value: f64,
    pub watchman_minimum: f64,
    pub watchman_maximum: f64,
}

#[repr(C)]
pub struct WatchmanProfileSnapshot {
    pub watchman_profile_bytes: *const u8,
    pub watchman_profile_length: usize,
}

#[repr(C)]
pub struct WatchmanSnapshot {
    pub watchman_presence: u8,
    pub watchman_fraction_presence: u8,
    pub watchman_persistence: u8,
    pub watchman_readiness: u8,
    pub watchman_restriction: u8,
    pub watchman_activation: u8,
    pub watchman_color_presence: u8,
    pub watchman_mode: i32,
    pub watchman_fraction: f64,
    pub watchman_color: [f64; 3],
    pub watchman_profile_bytes: *const u8,
    pub watchman_profile_length: usize,
    pub watchman_fields: *const WatchmanFieldSnapshot,
    pub watchman_fields_length: usize,
    pub watchman_profiles: *const WatchmanProfileSnapshot,
    pub watchman_profiles_length: usize,
}

pub type WatchmanViewSink = unsafe extern "system" fn(isize, *const WatchmanSnapshot);
