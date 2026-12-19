#[repr(C)]
pub struct SalveReadView {
    pub salve_reply_kind: u8,
    pub salve_standing: u8,
    pub salve_stage_repair: u8,
    pub salve_stage_persistence: u8,
    pub salve_stage_presence: u8,
    pub salve_salvage_activation: u8,
    pub salve_salvage_persistence: u8,
    pub salve_salvage_form: u8,
    pub salve_salvage_basis: u8,
    pub salve_salvage_availability: u8,
    pub salve_guard: u8,
    pub salve_scanning: u8,
    pub salve_result_kind: u8,
    pub salve_defect_kind: u8,
    pub salve_defect_prefix: u8,
    pub salve_fraction: f64,
    pub salve_defects: *const u8,
    pub salve_defect_count: usize,
    pub salve_detail_bytes: *const u8,
    pub salve_detail_length: usize,
}

pub type SalveReadSink = unsafe extern "system" fn(isize, *const SalveReadView);
