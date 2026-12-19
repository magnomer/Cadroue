#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LadingEntryItem {
    pub lading_entry_number: u64,
    pub lading_path_bytes: *const u8,
    pub lading_path_length: usize,
    pub lading_entry_seal: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LadingReadingView {
    pub lading_number_presence: u8,
    pub lading_number: u64,
    pub lading_entries: *const LadingEntryItem,
    pub lading_entry_count: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LadingSelectionView {
    pub lading_numbers: *const u64,
    pub lading_number_count: usize,
    pub lading_preview_presence: u8,
    pub lading_preview_bytes: *const u8,
    pub lading_preview_length: usize,
}

pub type LadingReadingSink = unsafe extern "system" fn(isize, *const LadingReadingView);
pub type LadingSelectionSink = unsafe extern "system" fn(isize, *const LadingSelectionView);
