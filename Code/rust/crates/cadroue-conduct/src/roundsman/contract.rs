#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RoundsmanFilterItem {
    pub roundsman_filter_byte: *const u8,
    pub roundsman_filter_length: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RoundsmanRowItem {
    pub roundsman_row_feature: u8,
    pub roundsman_row_group: u8,
    pub roundsman_row_state: u8,
    pub roundsman_filter_pointer: *const RoundsmanFilterItem,
    pub roundsman_row_count: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RoundsmanReadingItem {
    pub roundsman_revision_presence: u8,
    pub roundsman_revision_byte: *const u8,
    pub roundsman_revision_length: usize,
    pub roundsman_location_kind: u8,
    pub roundsman_location_byte: *const u8,
    pub roundsman_location_length: usize,
    pub roundsman_shortfall: usize,
    pub roundsman_row_pointer: *const RoundsmanRowItem,
    pub roundsman_reading_count: usize,
}

pub type RoundsmanReadingSink = unsafe extern "system" fn(isize, *const RoundsmanReadingItem);
