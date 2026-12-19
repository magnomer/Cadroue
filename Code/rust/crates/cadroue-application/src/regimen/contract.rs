#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegimenBalanceMethod {
    RegimenBalanceAverage,
    RegimenBalanceExtremum,
    RegimenBalanceMedian,
    RegimenBalanceManual,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegimenHistogram {
    pub regimen_histogram_master: [u32; 256],
    pub regimen_histogram_red: [u32; 256],
    pub regimen_histogram_green: [u32; 256],
    pub regimen_histogram_blue: [u32; 256],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RegimenFrameTiming {
    pub regimen_frame_slice: u64,
    pub regimen_frame_timeout: u64,
    pub regimen_frame_drain: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegimenFrameOrder<'frame> {
    pub regimen_frame_encoder: &'frame str,
    pub regimen_frame_source: &'frame str,
    pub regimen_frame_cursor: f64,
    pub regimen_frame_region: Option<(f64, f64)>,
    pub regimen_frame_timing: RegimenFrameTiming,
}

pub trait RegimenContract {
    fn regimen_sample_read(
        &self,
        regimen_sample_order: &RegimenFrameOrder<'_>,
        regimen_sample_method: RegimenBalanceMethod,
        regimen_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Option<[u8; 3]>;

    fn regimen_histogram_read(
        &self,
        regimen_sample_order: &RegimenFrameOrder<'_>,
        regimen_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Option<RegimenHistogram>;
}
