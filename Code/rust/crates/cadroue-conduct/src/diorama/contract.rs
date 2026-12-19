use crate::conduct::ConductStringItem;

#[repr(C)]
pub struct DioramaViewItem {
    pub diorama_entry_pointer: *const ConductStringItem,
    pub diorama_entry_count: usize,
    pub diorama_active_name: ConductStringItem,
    pub diorama_dirty_flag: u8,
}

#[repr(C)]
pub struct DioramaLayoutItem {
    pub diorama_identity: [u8; 16],
    pub diorama_width_pointer: *const f64,
    pub diorama_width_count: usize,
    pub diorama_fold_pointer: *const usize,
    pub diorama_fold_count: usize,
    pub diorama_export_hiding: u8,
}

#[repr(C)]
pub struct DioramaRestoreItem {
    pub diorama_layout_pointer: *const DioramaLayoutItem,
    pub diorama_layout_count: usize,
    pub diorama_restore_acceptance: u8,
    pub diorama_restore_presence: u8,
    pub diorama_restore_reason: ConductStringItem,
}

pub type DioramaViewSink = unsafe extern "system" fn(isize, *const DioramaViewItem);
pub type DioramaRestoreSink = unsafe extern "system" fn(isize, *const DioramaRestoreItem);
