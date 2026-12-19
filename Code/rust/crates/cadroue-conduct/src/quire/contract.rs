#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct QuireTitleItem {
    pub quire_identity: [u8; 16],
    pub quire_kind: u8,
    pub quire_name_presence: u8,
    pub quire_name_byte: *const u8,
    pub quire_name_length: usize,
    pub quire_ordinal_presence: u8,
    pub quire_ordinal: u32,
    pub quire_selection: u8,
}

pub type QuireTitleSink = unsafe extern "system" fn(isize, *const QuireTitleItem, usize);
