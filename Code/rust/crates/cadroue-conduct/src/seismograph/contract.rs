#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SeismographWordPair {
    pub seismograph_low_word: u64,
    pub seismograph_high_word: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SeismographReadInput {
    pub seismograph_tab: [u8; 16],
    pub seismograph_lane: u8,
    pub seismograph_column_count: u32,
    pub seismograph_origin: SeismographWordPair,
    pub seismograph_limit: SeismographWordPair,
}

pub type SeismographReadSink = unsafe extern "system" fn(isize, u8, *const u16, usize);
