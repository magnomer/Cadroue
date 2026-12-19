#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForemanGateInput {
    pub foreman_stamp: u64,
    pub foreman_target: [u8; 16],
    pub foreman_item: [u8; 16],
    pub foreman_order: u8,
    pub foreman_flag: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ForemanGateReply {
    pub foreman_stamp: u64,
    pub foreman_count: usize,
    pub foreman_total: usize,
    pub foreman_deletion: usize,
    pub foreman_hold: usize,
    pub foreman_blockage: usize,
    pub foreman_detail_presence: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForemanRefusalView {
    pub foreman_detail_bytes: *const u8,
    pub foreman_detail_length: usize,
    pub foreman_kind: u8,
    pub foreman_detail_presence: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForemanExitView {
    pub foreman_exit_presence: u8,
    pub foreman_exit_code: i32,
    pub foreman_key_bytes: *const u8,
    pub foreman_key_length: usize,
    pub foreman_symbol_presence: u8,
    pub foreman_symbol_bytes: *const u8,
    pub foreman_symbol_length: usize,
    pub foreman_exit_visibility: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForemanFaultView {
    pub foreman_cause_refusal: ForemanRefusalView,
    pub foreman_exit: ForemanExitView,
    pub foreman_presence: u8,
    pub foreman_cause_kind: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForemanSnapshotView {
    pub foreman_output_bytes: *const u8,
    pub foreman_output_length: usize,
    pub foreman_fraction: f64,
    pub foreman_message_bytes: *const u8,
    pub foreman_message_length: usize,
    pub foreman_stage: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForemanStatusView {
    pub foreman_stations: usize,
    pub foreman_total: usize,
    pub foreman_completion: usize,
    pub foreman_backlog: usize,
    pub foreman_name_bytes: *const u8,
    pub foreman_name_length: usize,
    pub foreman_snapshot_items: *const ForemanSnapshotView,
    pub foreman_snapshot_count: usize,
    pub foreman_fault: ForemanFaultView,
    pub foreman_ordinal: u32,
    pub foreman_station: [u8; 16],
    pub foreman_presence: u8,
    pub foreman_tab_presence: u8,
    pub foreman_running: u8,
    pub foreman_respite: u8,
    pub foreman_suspension: u8,
    pub foreman_automation: u8,
    pub foreman_removal: u8,
    pub foreman_name_presence: u8,
    pub foreman_ordinal_presence: u8,
    pub foreman_caution: u8,
    pub foreman_availability: u8,
}

pub type ForemanStatusSink = unsafe extern "system" fn(isize, *const ForemanStatusView);
