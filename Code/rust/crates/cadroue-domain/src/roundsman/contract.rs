use alloc::{string::String, vec::Vec};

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
pub enum TrialRefusal {
    TrialAbsence,
    TrialRejection,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManifestEntry {
    pub manifest_entry_group: Option<RoundsmanGroup>,
    pub manifest_entry_name: String,
    pub manifest_entry_family: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TrialCase {
    pub trial_case_kind: RoundsmanGroup,
    pub trial_case_family: Option<String>,
    pub trial_case_encoder: String,
    pub trial_case_specification: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TrialRow {
    pub trial_row_family: Option<String>,
    pub trial_row_encoder: String,
    pub trial_row_success: bool,
    pub trial_row_detail: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ManifestLocation {
    ManifestLocationFolder(String),
    ManifestLocationSearch,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ManifestFilterReading {
    ManifestFilterPresence(Vec<String>),
    ManifestFilterAbsence,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ManifestRefusal {
    ManifestUnavailabilityRefusal(String, ManifestLocation),
    ManifestRefusalExecution(String, ManifestLocation),
    ManifestCancellationRefusal,
    ManifestDriftRefusal,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManifestEvidence {
    pub manifest_evidence_volume: u64,
    pub manifest_evidence_file: [u8; 16],
    pub manifest_evidence_revision: Option<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ManifestOperationOrder {
    pub manifest_operation_folder: String,
    pub manifest_operation_name: String,
    pub manifest_operation_filters: bool,
    pub manifest_operation_trials: Vec<TrialCase>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManifestOperationAnswer {
    pub manifest_answer_rows: Vec<TrialRow>,
    pub manifest_answer_filters: Option<ManifestFilterReading>,
    pub manifest_answer_location: ManifestLocation,
    pub manifest_answer_evidence: ManifestEvidence,
}

pub trait ManifestPort: Send + Sync {
    fn manifest_operation_run(
        &self,
        manifest_order: &ManifestOperationOrder,
        manifest_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Result<ManifestOperationAnswer, ManifestRefusal>;
}

pub trait RoundsmanContract {
    fn roundsman_case_resolve(
        roundsman_group: RoundsmanGroup,
        roundsman_encoder: Option<&str>,
    ) -> Result<TrialCase, TrialRefusal>;
    fn roundsman_case_check(
        roundsman_case: &TrialCase,
        roundsman_listing: &[ManifestEntry],
    ) -> Option<TrialCase>;

    fn roundsman_finding_resolve(
        roundsman_version: Option<&str>,
        roundsman_filters: Option<&ManifestFilterReading>,
    ) -> RoundsmanFinding;
}
