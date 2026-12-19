#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SortieOptionItem {
    pub sortie_target_kind: u8,
    pub sortie_target_tab: [u8; 16],
    pub sortie_kind_presence: u8,
    pub sortie_kind: u8,
    pub sortie_ordinal_presence: u8,
    pub sortie_ordinal: u32,
    pub sortie_name_presence: u8,
    pub sortie_name_byte: *const u8,
    pub sortie_name_length: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SortieFaceItem {
    pub sortie_target_kind: u8,
    pub sortie_target_tab: [u8; 16],
    pub sortie_automation: u8,
    pub sortie_visibility: u8,
    pub sortie_auto_visibility: u8,
    pub sortie_option_pointer: *const SortieOptionItem,
    pub sortie_option_count: usize,
}

pub type SortieFaceSink = unsafe extern "system" fn(isize, *const SortieFaceItem);

#[repr(C)]
pub struct SortiePreviewItem {
    pub sortie_picture: crate::conduct::ConductStringItem,
    pub sortie_sound: crate::conduct::ConductStringItem,
}

pub type SortiePreviewSink = unsafe extern "system" fn(isize, *const SortiePreviewItem);

#[repr(C)]
#[derive(Default)]
pub struct SortieAdmission {
    pub sortie_serial: u64,
}

#[repr(C)]
pub struct SortieRowItem {
    pub sortie_ordinal: usize,
    pub sortie_path: crate::conduct::ConductStringItem,
    pub sortie_group: crate::conduct::ConductStringItem,
    pub sortie_jobs: usize,
    pub sortie_status: u8,
    pub sortie_skip: u8,
    pub sortie_reason: u8,
}

#[repr(C)]
#[derive(Default)]
pub struct SortieReceiptItem {
    pub sortie_kind: u8,
    pub sortie_serial: u64,
    pub sortie_tab: [u8; 16],
    pub sortie_pending_serial: u64,
    pub sortie_pending_tab: [u8; 16],
    pub sortie_jobs: usize,
    pub sortie_omission: usize,
    pub sortie_refusal: usize,
    pub sortie_uncertainty: usize,
    pub sortie_total: usize,
    pub sortie_ending: u8,
    pub sortie_gesture: u8,
    pub sortie_reason: u8,
    pub sortie_path_presence: u8,
    pub sortie_path: crate::conduct::ConductStringItem,
    pub sortie_page_count: u64,
    pub sortie_row_pointer: *const SortieRowItem,
    pub sortie_row_count: usize,
}

pub type SortieReceiptSink = unsafe extern "system" fn(isize, *const SortieReceiptItem);
