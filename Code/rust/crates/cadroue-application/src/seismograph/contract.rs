use alloc::{string::String, vec::Vec};

use crate::marshal::contract::{MarshalStatus, MarshalToken, MarshalWake};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SeismographOrder {
    pub seismograph_order_path: String,
    pub seismograph_order_duration: u64,
    pub seismograph_order_graph: Option<String>,
    pub seismograph_order_folder: String,
    pub seismograph_order_level: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SeismographReading {
    pub seismograph_reading_peak: Vec<u8>,
    pub seismograph_reading_duration: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SeismographRefusal {
    SeismographRefusalCancellation,
    SeismographRefusalRange(String),
    SeismographRefusalFailure(String),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SeismographSeverity {
    SeismographSeverityInfo,
    SeismographSeverityCaution,
    SeismographSeverityFault,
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

pub trait SeismographContract {
    fn seismograph_work_start(
        &self,
        seismograph_order: SeismographOrder,
        seismograph_wake: Option<MarshalWake<SeismographReport>>,
    ) -> Result<MarshalToken, String>;

    fn seismograph_work_cancel(&self, seismograph_token: MarshalToken) -> MarshalStatus;

    fn seismograph_work_clear(&self, seismograph_token: MarshalToken) -> MarshalStatus;

    fn seismograph_drain_run(
        &self,
        seismograph_token_list: &[MarshalToken],
        seismograph_timeout: u64,
    ) -> Vec<MarshalStatus>;

    fn seismograph_leaf_read(&self, seismograph_path: &str) -> String;

    fn seismograph_notice_record(
        &self,
        seismograph_severity: SeismographSeverity,
        seismograph_summary: &str,
        seismograph_detail: Option<&str>,
    );
}
