#[repr(C)]
pub struct FormularyInput {
    pub formulary_kind: u8,
    pub formulary_gesture: u8,
    pub formulary_direction: i32,
    pub formulary_tab: *const [u8; 16],
    pub formulary_target: u64,
    pub formulary_position: usize,
    pub formulary_payload: *const u16,
    pub formulary_payload_length: usize,
    pub formulary_eligibility: *const u64,
    pub formulary_eligibility_length: usize,
    pub formulary_order: *const u64,
    pub formulary_order_length: usize,
}

#[repr(C)]
pub struct FormularyPresetSnapshot {
    pub formulary_identifier: u64,
    pub formulary_name_bytes: *const u8,
    pub formulary_name_length: usize,
    pub formulary_label_bytes: *const u8,
    pub formulary_label_length: usize,
    pub formulary_origin: u8,
    pub formulary_modification: u8,
    pub formulary_support: u8,
    pub formulary_hindrance_presence: u8,
    pub formulary_abilities: *const u8,
    pub formulary_abilities_length: usize,
}

#[repr(C)]
pub struct FormularyGroupSnapshot {
    pub formulary_name_presence: u8,
    pub formulary_origin: u8,
    pub formulary_name_bytes: *const u8,
    pub formulary_name_length: usize,
    pub formulary_presets: *const FormularyPresetSnapshot,
    pub formulary_presets_length: usize,
}

#[repr(C)]
pub struct FormularySnapshot {
    pub formulary_verdict: u8,
    pub formulary_blockage: u8,
    pub formulary_identifier: u64,
    pub formulary_detail_bytes: *const u8,
    pub formulary_detail_length: usize,
    pub formulary_selection_bytes: *const u8,
    pub formulary_selection_length: usize,
    pub formulary_container_bytes: *const u8,
    pub formulary_container_length: usize,
    pub formulary_video_bytes: *const u8,
    pub formulary_video_length: usize,
    pub formulary_audio_bytes: *const u8,
    pub formulary_audio_length: usize,
    pub formulary_output_bytes: *const u8,
    pub formulary_output_length: usize,
    pub formulary_groups: *const FormularyGroupSnapshot,
    pub formulary_groups_length: usize,
}

pub type FormularyViewSink = unsafe extern "system" fn(isize, *const FormularySnapshot);
