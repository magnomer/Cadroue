use alloc::{string::String, sync::Arc, vec::Vec};

use cadroue_application::roundsman::RoundsmanEntrance as RoundsmanUnit;
use cadroue_application::roundsman::contract::RoundsmanRefusal;

pub use crate::roundsman::{RoundsmanDrain, RoundsmanSession};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoundsmanGroup {
    RoundsmanGroupVideo,
    RoundsmanGroupAudio,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoundsmanFeature {
    RoundsmanBrightness,
    RoundsmanContrast,
    RoundsmanGamma,
    RoundsmanSaturation,
    RoundsmanExposure,
    RoundsmanCurve,
    RoundsmanBalance,
    RoundsmanBalanceManual,
    RoundsmanCrop,
    RoundsmanRotation,
    RoundsmanFlip,
    RoundsmanScale,
    RoundsmanVolume,
    RoundsmanLoudness,
    RoundsmanDynamics,
    RoundsmanEqualizer,
    RoundsmanHighpass,
    RoundsmanLowpass,
    RoundsmanNoise,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoundsmanState {
    RoundsmanStateProbe,
    RoundsmanStateReadiness,
    RoundsmanStateAbsence,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoundsmanRow {
    pub roundsman_row_feature: RoundsmanFeature,
    pub roundsman_row_group: RoundsmanGroup,
    pub roundsman_row_filters: Vec<String>,
    pub roundsman_row_state: RoundsmanState,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoundsmanFinding {
    pub roundsman_finding_shortfall: usize,
    pub roundsman_finding_rows: Vec<RoundsmanRow>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RoundsmanLocation {
    RoundsmanLocationFolder(String),
    RoundsmanLocationSearch,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoundsmanReading {
    pub roundsman_reading_revision: Option<String>,
    pub roundsman_reading_location: RoundsmanLocation,
    pub roundsman_reading_finding: RoundsmanFinding,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoundsmanSettlement {
    pub roundsman_settlement_reading: RoundsmanReading,
    pub roundsman_settlement_completion: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoundsmanSnapshot {
    pub roundsman_snapshot_folder: String,
    pub roundsman_snapshot_completion: bool,
    pub roundsman_snapshot_reading: RoundsmanReading,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoundsmanDenial {
    RoundsmanDenialExhaustion,
    RoundsmanDenialWorker,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RoundsmanResult {
    RoundsmanResultAbsence,
    RoundsmanResultProbe,
    RoundsmanResultDenial(RoundsmanDenial),
    RoundsmanResultFailure(RoundsmanReading),
    RoundsmanResultSuccess(RoundsmanReading),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoundsmanCompletion {
    pub roundsman_completion_cancellation: bool,
    pub roundsman_completion_result: Result<RoundsmanSettlement, RoundsmanRefusal>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoundsmanCaseStream {
    RoundsmanCasePicture,
    RoundsmanCaseSound,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoundsmanCaseOrder {
    pub roundsman_order_folder: String,
    pub roundsman_order_revision: u64,
    pub roundsman_order_stream: RoundsmanCaseStream,
    pub roundsman_order_encoder: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoundsmanCaseEvidence {
    pub roundsman_evidence_volume: u64,
    pub roundsman_evidence_file: [u8; 16],
    pub roundsman_evidence_revision: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoundsmanCaseRow {
    pub roundsman_row_family: String,
    pub roundsman_row_encoder: String,
    pub roundsman_row_success: bool,
    pub roundsman_row_detail: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoundsmanCaseAnswer {
    pub roundsman_answer_rows: Vec<RoundsmanCaseRow>,
    pub roundsman_answer_evidence: RoundsmanCaseEvidence,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RoundsmanCaseRefusal {
    RoundsmanCaseUnavailability(String),
    RoundsmanCaseExecution(String),
    RoundsmanCaseCancellation,
    RoundsmanCaseDrift,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoundsmanCaseResult {
    pub roundsman_result_revision: u64,
    pub roundsman_result_answer: Result<RoundsmanCaseAnswer, RoundsmanCaseRefusal>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoundsmanCaseCompletion {
    pub roundsman_completion_cancellation: bool,
    pub roundsman_completion_result: Option<RoundsmanCaseResult>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoundsmanCaseDenial {
    RoundsmanCaseAbsence,
    RoundsmanCaseRunning,
    RoundsmanCaseExhaustion,
    RoundsmanCaseWorker,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RoundsmanCaseReading {
    pub roundsman_case_running: bool,
    pub roundsman_case_failure: bool,
    pub roundsman_case_cancellation: bool,
    pub roundsman_case_rows: Vec<RoundsmanCaseRow>,
    pub roundsman_case_revision: Option<u64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RoundsmanCaseNotice {
    pub roundsman_notice_key: [u8; 16],
    pub roundsman_notice_stream: RoundsmanCaseStream,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RoundsmanCaseFault {
    RoundsmanFaultAbsence,
    RoundsmanFaultDrift,
    RoundsmanFaultDetail(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoundsmanCaseSettlement {
    pub roundsman_settlement_notice: Option<RoundsmanCaseNotice>,
    pub roundsman_settlement_fault: Option<RoundsmanCaseFault>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RoundsmanReport {
    RoundsmanProbeNotice(RoundsmanCompletion),
    RoundsmanCaseNotice(RoundsmanCaseCompletion),
}

pub type RoundsmanWake = Arc<dyn Fn(u64, RoundsmanReport) + Send + Sync>;

pub trait RoundsmanContract {
    fn roundsman_create(
        &self,
        roundsman_unit: RoundsmanUnit,
        roundsman_wake: Option<RoundsmanWake>,
    ) -> RoundsmanSession;

    fn roundsman_open(
        &self,
        roundsman_session: &mut RoundsmanSession,
        roundsman_folder: &str,
    ) -> Result<Option<RoundsmanReading>, RoundsmanDenial>;

    fn roundsman_read(&self, roundsman_session: &RoundsmanSession) -> Option<RoundsmanReading>;

    fn roundsman_result_read(
        &self,
        roundsman_session: &RoundsmanSession,
        roundsman_folder: &str,
    ) -> RoundsmanResult;

    fn roundsman_check(
        &self,
        roundsman_session: &mut RoundsmanSession,
        roundsman_folder: &str,
    ) -> Result<(), RoundsmanDenial>;

    fn roundsman_cancel(&self, roundsman_session: &mut RoundsmanSession);

    fn roundsman_finish(
        &self,
        roundsman_session: &mut RoundsmanSession,
        roundsman_serial: u64,
        roundsman_folder: Option<&str>,
    ) -> Option<RoundsmanSnapshot>;

    fn roundsman_case_start(
        &self,
        roundsman_session: &mut RoundsmanSession,
        roundsman_key: [u8; 16],
        roundsman_order: RoundsmanCaseOrder,
    ) -> Result<(), RoundsmanCaseDenial>;

    fn roundsman_case_read(
        &self,
        roundsman_session: &RoundsmanSession,
        roundsman_key: [u8; 16],
        roundsman_availability: bool,
        roundsman_stream: RoundsmanCaseStream,
    ) -> Result<RoundsmanCaseReading, RoundsmanCaseDenial>;

    fn roundsman_case_cancel(
        &self,
        roundsman_session: &mut RoundsmanSession,
        roundsman_key: [u8; 16],
    );

    fn roundsman_case_find(
        &self,
        roundsman_session: &RoundsmanSession,
        roundsman_serial: u64,
    ) -> Option<[u8; 16]>;

    fn roundsman_case_finish(
        &self,
        roundsman_session: &mut RoundsmanSession,
        roundsman_serial: u64,
        roundsman_key: [u8; 16],
        roundsman_availability: bool,
        roundsman_current: Option<u64>,
    ) -> Option<RoundsmanCaseSettlement>;

    fn roundsman_case_remove(
        &self,
        roundsman_session: &mut RoundsmanSession,
        roundsman_keys: &[[u8; 16]],
    ) -> RoundsmanDrain;

    fn roundsman_close(&self, roundsman_session: RoundsmanSession) -> RoundsmanDrain;

    fn roundsman_drain_run(&self, roundsman_drain: RoundsmanDrain);
}
