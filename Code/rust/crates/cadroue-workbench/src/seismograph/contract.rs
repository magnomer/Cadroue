use alloc::{string::String, sync::Arc, vec::Vec};

use crate::footage::contract::FootageObservation;

pub use crate::seismograph::{SeismographDrain, SeismographSession};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SeismographLane {
    SeismographSourceLane,
    SeismographTreatedLane,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SeismographStatus {
    SeismographEmptyStatus,
    SeismographLoadingStatus,
    SeismographReadyStatus,
    SeismographAbsentStatus,
    SeismographUpdatingStatus,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SeismographSource {
    pub seismograph_source_path: String,
    pub seismograph_source_duration: u128,
    pub seismograph_source_audio: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SeismographView {
    pub seismograph_view_status: SeismographStatus,
    pub seismograph_view_levels: Vec<u16>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SeismographNotice;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SeismographReading {
    pub seismograph_reading_peaks: Vec<u8>,
    pub seismograph_reading_milliseconds: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SeismographRefusal {
    SeismographRefusalCancellation,
    SeismographRefusalRange(String),
    SeismographRefusalFailure(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SeismographReport {
    SeismographStoredNotice {
        seismograph_notice_peaks: Vec<u8>,
    },
    SeismographScanNotice {
        seismograph_notice_reply: Result<SeismographReading, SeismographRefusal>,
        seismograph_save_failure: Option<String>,
    },
}

pub type SeismographWake = Arc<dyn Fn([u8; 16], u64, SeismographReport) + Send + Sync>;

pub trait SeismographContract {
    fn seismograph_source_build(
        &self,
        seismograph_path: String,
        footage_observation: &FootageObservation,
    ) -> SeismographSource;

    fn seismograph_start(
        &self,
        seismograph_session: &mut SeismographSession,
        seismograph_tab: [u8; 16],
        seismograph_lane: SeismographLane,
        seismograph_source: SeismographSource,
        seismograph_graph: Option<String>,
    ) -> Option<SeismographNotice>;

    fn seismograph_read(
        &self,
        seismograph_session: &SeismographSession,
        seismograph_tab: [u8; 16],
        seismograph_lane: SeismographLane,
        seismograph_origin: u128,
        seismograph_limit: u128,
        seismograph_columns: u32,
    ) -> SeismographView;

    fn seismograph_tab_reset(
        &self,
        seismograph_session: &mut SeismographSession,
        seismograph_tab: [u8; 16],
    ) -> Vec<SeismographNotice>;

    fn seismograph_tab_remove(
        &self,
        seismograph_session: &mut SeismographSession,
        seismograph_tab: [u8; 16],
    );

    fn seismograph_toggle_read(
        &self,
        seismograph_session: &SeismographSession,
        seismograph_tab: [u8; 16],
    ) -> Option<bool>;

    fn seismograph_toggle_set(
        &self,
        seismograph_session: &mut SeismographSession,
        seismograph_tab: [u8; 16],
        seismograph_flag: bool,
    );

    fn seismograph_close(&self, seismograph_session: &mut SeismographSession) -> SeismographDrain;

    fn seismograph_drain_run(&self, seismograph_drain: SeismographDrain);
}
