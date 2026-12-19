use crate::conduct::{ConductOptionItem, ConductStringItem};
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HeadcountLineItem {
    pub headcount_identity: [u8; 16],
    pub headcount_kind: u8,
    pub headcount_tab_byte: *const u8,
    pub headcount_tab_length: usize,
    pub headcount_name: ConductOptionItem<ConductStringItem>,
    pub headcount_line_measurement: u8,
    pub headcount_urgency: u8,
    pub headcount_low_word: u64,
    pub headcount_high_word: u64,
    pub headcount_fraction: f64,
    pub headcount_condition: u8,
    pub headcount_keeper: u8,
    pub headcount_ratio: ConductOptionItem<f64>,
    pub headcount_stage: u8,
    pub headcount_subject: u8,
    pub headcount_selection: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HeadcountGroupItem {
    pub headcount_name: ConductOptionItem<ConductStringItem>,
    pub headcount_line_pointer: *const HeadcountLineItem,
    pub headcount_line_count: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HeadcountSheetItem {
    pub headcount_batch: [u8; 16],
    pub headcount_opening: ConductOptionItem<i64>,
    pub headcount_input_number: usize,
    pub headcount_completion: u8,
    pub headcount_selection: u8,
    pub headcount_group_pointer: *const HeadcountGroupItem,
    pub headcount_group_count: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HeadcountViewItem {
    pub headcount_sharing: u8,
    pub headcount_sheet_pointer: *const HeadcountSheetItem,
    pub headcount_sheet_count: usize,
}

pub type HeadcountViewSink = unsafe extern "system" fn(isize, *const HeadcountViewItem);
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HeadcountExtraItem {
    pub headcount_key: ConductStringItem,
    pub headcount_value: ConductStringItem,
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HeadcountSideItem {
    pub headcount_size_state: u8,
    pub headcount_size: i64,
    pub headcount_width: i32,
    pub headcount_height: i32,
    pub headcount_scale_state: u8,
    pub headcount_scale: ConductStringItem,
    pub headcount_frequency: f64,
    pub headcount_rate_state: u8,
    pub headcount_rate: ConductStringItem,
    pub headcount_interval_state: u8,
    pub headcount_keyframe: f64,
    pub headcount_duration_state: u8,
    pub headcount_duration: i64,
    pub headcount_loudness_state: u8,
    pub headcount_loudness: f64,
    pub headcount_coding: ConductOptionItem<ConductStringItem>,
    pub headcount_bitrate: ConductOptionItem<i64>,
    pub headcount_samplerate: ConductOptionItem<i32>,
    pub headcount_extension: ConductOptionItem<ConductStringItem>,
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HeadcountMeterItem {
    pub headcount_span: ConductOptionItem<i64>,
    pub headcount_speed: ConductOptionItem<f64>,
    pub headcount_ratio: ConductOptionItem<f64>,
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HeadcountEncodingItem {
    pub headcount_mode: ConductStringItem,
    pub headcount_stream: ConductStringItem,
    pub headcount_conversion: u8,
    pub headcount_encoder: ConductStringItem,
    pub headcount_control: ConductStringItem,
    pub headcount_quality: ConductStringItem,
    pub headcount_speed: ConductOptionItem<ConductStringItem>,
    pub headcount_pixel: ConductStringItem,
    pub headcount_extra_pointer: *const HeadcountExtraItem,
    pub headcount_extra_count: usize,
    pub headcount_samplerate: ConductStringItem,
    pub headcount_channels: ConductStringItem,
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HeadcountExitItem {
    pub headcount_exit_presence: u8,
    pub headcount_exit_code: i32,
    pub headcount_exit_key: ConductStringItem,
    pub headcount_symbol_presence: u8,
    pub headcount_exit_symbol: ConductStringItem,
    pub headcount_exit_visibility: u8,
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HeadcountJobItem {
    pub headcount_source: HeadcountSideItem,
    pub headcount_output: HeadcountSideItem,
    pub headcount_sound: u8,
    pub headcount_meter: HeadcountMeterItem,
    pub headcount_condition: u8,
    pub headcount_phase: u8,
    pub headcount_keeper: u8,
    pub headcount_message: ConductStringItem,
    pub headcount_exit: HeadcountExitItem,
    pub headcount_tab: ConductStringItem,
    pub headcount_source_pointer: *const ConductStringItem,
    pub headcount_source_count: usize,
    pub headcount_destination: ConductStringItem,
    pub headcount_creation: i64,
    pub headcount_onset: ConductOptionItem<i64>,
    pub headcount_terminus: ConductOptionItem<i64>,
    pub headcount_attempt_number: i32,
    pub headcount_urgency: u8,
    pub headcount_video: HeadcountEncodingItem,
    pub headcount_audio: HeadcountEncodingItem,
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HeadcountBatchItem {
    pub headcount_meter: HeadcountMeterItem,
    pub headcount_source_total: ConductOptionItem<i64>,
    pub headcount_output_total: ConductOptionItem<i64>,
    pub headcount_source_pointer: *const ConductStringItem,
    pub headcount_source_count: usize,
    pub headcount_output_pointer: *const ConductStringItem,
    pub headcount_output_count: usize,
}

pub type HeadcountJobSink = unsafe extern "system" fn(isize, *const HeadcountJobItem);
pub type HeadcountBatchSink = unsafe extern "system" fn(isize, *const HeadcountBatchItem);
