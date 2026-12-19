use alloc::{string::String, vec::Vec};

use crate::marshal::contract::{MarshalStatus, MarshalToken, MarshalWake};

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
pub struct RoundsmanCapability {
    pub roundsman_capability_feature: RoundsmanFeature,
    pub roundsman_capability_group: RoundsmanGroup,
    pub roundsman_capability_filters: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoundsmanState {
    RoundsmanStateProbe,
    RoundsmanStateReadiness,
    RoundsmanStateAbsence,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RoundsmanRow {
    pub roundsman_row_capability: RoundsmanCapability,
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
pub struct RoundsmanEvidence {
    pub roundsman_evidence_volume: u64,
    pub roundsman_evidence_file: [u8; 16],
    pub roundsman_evidence_revision: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoundsmanCaseRow {
    pub roundsman_case_family: Option<String>,
    pub roundsman_case_encoder: String,
    pub roundsman_case_success: bool,
    pub roundsman_case_detail: Option<String>,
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoundsmanRefusal {
    RoundsmanRefusalCancellation,
    RoundsmanRefusalDrift,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RoundsmanOperationRefusal {
    RoundsmanOperationAbsence,
    RoundsmanOperationRejection,
    RoundsmanOperationUnavailability(String, RoundsmanLocation),
    RoundsmanOperationExecution(String, RoundsmanLocation),
    RoundsmanOperationCancellation,
    RoundsmanOperationDrift,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoundsmanAnswer {
    pub roundsman_answer_rows: Vec<RoundsmanCaseRow>,
    pub roundsman_answer_evidence: RoundsmanEvidence,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RoundsmanOrder {
    RoundsmanProbeOrder {
        roundsman_order_folder: String,
    },
    RoundsmanCaseOrder {
        roundsman_order_folder: String,
        roundsman_order_revision: u64,
        roundsman_order_group: RoundsmanGroup,
        roundsman_order_encoder: Option<String>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RoundsmanReport {
    RoundsmanProbeNotice(Result<RoundsmanSettlement, RoundsmanRefusal>),
    RoundsmanCaseNotice {
        roundsman_notice_revision: u64,
        roundsman_notice_answer: Result<RoundsmanAnswer, RoundsmanOperationRefusal>,
    },
}

pub trait RoundsmanContract {
    fn roundsman_work_start(
        &self,
        roundsman_order: RoundsmanOrder,
        roundsman_wake: Option<MarshalWake<RoundsmanReport>>,
    ) -> Result<MarshalToken, String>;

    fn roundsman_work_cancel(&self, roundsman_token: MarshalToken) -> MarshalStatus;

    fn roundsman_work_clear(&self, roundsman_token: MarshalToken) -> MarshalStatus;

    fn roundsman_drain_run(
        &self,
        roundsman_token_list: &[MarshalToken],
        roundsman_timeout: u64,
    ) -> Vec<MarshalStatus>;

    fn roundsman_absence_create(&self) -> RoundsmanSettlement;
}
