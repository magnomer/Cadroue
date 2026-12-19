pub type FootagePathSink = unsafe extern "system" fn(isize, *const u8, usize);

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct FootageTrackItem {
    pub footage_track_index: u32,
    pub footage_track_stream: u8,
    pub footage_coding_presence: u8,
    pub footage_track_selection: u8,
    pub footage_track_availability: u8,
    pub footage_coding_bytes: *const u8,
    pub footage_coding_length: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct FootageTrackView {
    pub footage_track_list: *const FootageTrackItem,
    pub footage_track_count: usize,
    pub footage_track_opening: u64,
    pub footage_track_inheritance: u8,
}

pub type FootageTrackSink = unsafe extern "system" fn(isize, *const FootageTrackView);
