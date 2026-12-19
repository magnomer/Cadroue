#[repr(C)]
pub struct BlueprintVideoSnapshot {
    pub blueprint_mode: u8,
    pub blueprint_width_presence: u8,
    pub blueprint_height_presence: u8,
    pub blueprint_reactivity: u8,
    pub blueprint_width: u32,
    pub blueprint_height: u32,
    pub blueprint_encoder_bytes: *const u8,
    pub blueprint_encoder_length: usize,
    pub blueprint_rate_bytes: *const u8,
    pub blueprint_rate_length: usize,
    pub blueprint_quality_bytes: *const u8,
    pub blueprint_quality_length: usize,
    pub blueprint_speed_bytes: *const u8,
    pub blueprint_speed_length: usize,
    pub blueprint_framerate_bytes: *const u8,
    pub blueprint_framerate_length: usize,
    pub blueprint_layout_bytes: *const u8,
    pub blueprint_layout_length: usize,
}

#[repr(C)]
pub struct BlueprintAudioSnapshot {
    pub blueprint_inclusion: u8,
    pub blueprint_mode: u8,
    pub blueprint_sample_presence: u8,
    pub blueprint_sample: u32,
    pub blueprint_encoder_bytes: *const u8,
    pub blueprint_encoder_length: usize,
    pub blueprint_rate_bytes: *const u8,
    pub blueprint_rate_length: usize,
    pub blueprint_quality_bytes: *const u8,
    pub blueprint_quality_length: usize,
    pub blueprint_speed_bytes: *const u8,
    pub blueprint_speed_length: usize,
    pub blueprint_channel_bytes: *const u8,
    pub blueprint_channel_length: usize,
}

#[repr(C)]
pub struct BlueprintOptionSnapshot {
    pub blueprint_option_bytes: *const u8,
    pub blueprint_option_length: usize,
}

#[repr(C)]
pub struct BlueprintReadingSnapshot {
    pub blueprint_option_pointer: *const BlueprintOptionSnapshot,
    pub blueprint_container_count: usize,
    pub blueprint_extension_count: usize,
    pub blueprint_video_count: usize,
    pub blueprint_audio_count: usize,
    pub blueprint_format_issue: u8,
    pub blueprint_revision: u64,
    pub blueprint_container_bytes: *const u8,
    pub blueprint_container_length: usize,
    pub blueprint_extension_bytes: *const u8,
    pub blueprint_extension_length: usize,
    pub blueprint_pattern_bytes: *const u8,
    pub blueprint_pattern_length: usize,
    pub blueprint_collision_bytes: *const u8,
    pub blueprint_collision_length: usize,
    pub blueprint_suffix_bytes: *const u8,
    pub blueprint_suffix_length: usize,
    pub blueprint_location_bytes: *const u8,
    pub blueprint_location_length: usize,
    pub blueprint_folder_bytes: *const u8,
    pub blueprint_folder_length: usize,
    pub blueprint_video: BlueprintVideoSnapshot,
    pub blueprint_audio: BlueprintAudioSnapshot,
}

#[repr(C)]
pub struct BlueprintRowSnapshot {
    pub blueprint_success: u8,
    pub blueprint_family_bytes: *const u8,
    pub blueprint_family_length: usize,
    pub blueprint_encoder_bytes: *const u8,
    pub blueprint_encoder_length: usize,
    pub blueprint_detail_bytes: *const u8,
    pub blueprint_detail_length: usize,
}

#[repr(C)]
pub struct BlueprintTrialSnapshot {
    pub blueprint_running: u8,
    pub blueprint_failure: u8,
    pub blueprint_cancellation: u8,
    pub blueprint_revision_presence: u8,
    pub blueprint_revision: u64,
    pub blueprint_rows: *const BlueprintRowSnapshot,
    pub blueprint_rows_length: usize,
}

pub type BlueprintReadingSink = unsafe extern "system" fn(isize, *const BlueprintReadingSnapshot);

pub type BlueprintTrialSink = unsafe extern "system" fn(isize, *const BlueprintTrialSnapshot);
