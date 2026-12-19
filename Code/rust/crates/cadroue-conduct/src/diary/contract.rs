use crate::conduct::ConductStringItem;

#[repr(C)]
pub struct DiaryExitItem {
    pub diary_exit_presence: u8,
    pub diary_exit_code: i32,
    pub diary_exit_key: ConductStringItem,
    pub diary_symbol_presence: u8,
    pub diary_exit_symbol: ConductStringItem,
    pub diary_exit_visibility: u8,
}

#[repr(C)]
pub struct DiaryEntryItem {
    pub diary_entry_sequence: u64,
    pub diary_entry_time: u64,
    pub diary_entry_kind: u8,
    pub diary_entry_summary: ConductStringItem,
    pub diary_detail_flag: u8,
    pub diary_entry_detail: ConductStringItem,
    pub diary_span_flag: u8,
    pub diary_entry_span: f64,
    pub diary_entry_exit: DiaryExitItem,
}

#[repr(C)]
pub struct DiaryEntriesItem {
    pub diary_entry_pointer: *const DiaryEntryItem,
    pub diary_entry_count: usize,
}

#[repr(C)]
pub struct DiaryFileItem {
    pub diary_file_name: ConductStringItem,
    pub diary_file_path: ConductStringItem,
}

#[repr(C)]
pub struct DiaryFilesItem {
    pub diary_file_pointer: *const DiaryFileItem,
    pub diary_file_count: usize,
}

pub type DiaryEntriesSink = unsafe extern "system" fn(isize, *const DiaryEntriesItem);
pub type DiaryFilesSink = unsafe extern "system" fn(isize, *const DiaryFilesItem);
