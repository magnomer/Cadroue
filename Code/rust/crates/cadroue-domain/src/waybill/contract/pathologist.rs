use alloc::{string::String, vec::Vec};

use super::{WaybillDirective, WaybillTiming};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PathologistFinding {
    pub pathologist_finding_kind: PathologistKind,
    pub pathologist_finding_restoration: PathologistRecovery,
    pub pathologist_finding_preservation: PathologistPreservation,
    pub pathologist_finding_proof: Vec<PathologistProof>,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum PathologistKind {
    PathologistKindContainer,
    PathologistKindTruncation,
    PathologistKindTransport,
    PathologistKindMetadata,
    PathologistKindIndex,
    PathologistKindFraming,
    PathologistKindConfiguration,
    PathologistKindTiming,
    PathologistSecondaryFault,
    PathologistSliceFault,
    PathologistCodedFault,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PathologistRecovery {
    PathologistFullRestoration,
    PathologistPrefixRestoration,
    PathologistDerivedRestoration,
    PathologistLossyRestoration,
    PathologistUnresolvedRestoration,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PathologistPreservation {
    PathologistExactPreservation,
    PathologistPreservationPacket,
    PathologistCodedPreservation,
    PathologistPreservationLoss,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PathologistProof {
    PathologistProofByte(u64),
    PathologistProofStream(u32),
    PathologistProofCount(u32, u32),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosisFault {
    PathologistUnknownLocation,
    DiagnosisFaultByte(u64),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosisTruncation {
    DiagnosisTruncationAbsence,
    DiagnosisTruncationTail(DiagnosisFault),
    DiagnosisFinalTruncation,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DiagnosisCount {
    pub diagnosis_declared_count: Option<u32>,
    pub diagnosis_observed_count: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PathologistTraversal {
    PathologistTraversalSuccess,
    PathologistSequentialFault,
    PathologistIgnoredFault,
    PathologistTraversalFailure,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DiagnosisIndex {
    pub pathologist_address_result: Option<DiagnosisFault>,
    pub diagnosis_index_traversal: PathologistTraversal,
    pub diagnosis_index_boundary: Option<DiagnosisFault>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiagnosisOpenedFacts {
    pub diagnosis_opened_carriage: Option<DiagnosisFault>,
    pub diagnosis_opened_metadata: DiagnosisCount,
    pub diagnosis_opened_index: DiagnosisIndex,
    pub diagnosis_opened_framing: Option<DiagnosisFault>,
    pub diagnosis_opened_configuration: Option<DiagnosisFault>,
    pub diagnosis_configuration_storage: bool,
    pub diagnosis_timing_streams: Vec<u32>,
    pub diagnosis_secondary_damage: bool,
    pub diagnosis_slice_damage: bool,
    pub diagnosis_coded_damage: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiagnosisFacts {
    pub diagnosis_container: Option<DiagnosisFault>,
    pub diagnosis_truncation: DiagnosisTruncation,
    pub diagnosis_opened_facts: Option<DiagnosisOpenedFacts>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckupReading {
    pub checkup_reading_facts: DiagnosisFacts,
    pub checkup_reading_directive: WaybillDirective,
    pub checkup_reading_timing: WaybillTiming,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckupRefusal {
    CheckupRefusalCancellation,
    CheckupRefusalFailure(String),
}

pub trait CheckupScanPort: Send + Sync {
    fn checkup_source_scan(
        &self,
        checkup_encoder: &str,
        checkup_probe: &str,
        checkup_path: &str,
        checkup_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Result<CheckupReading, CheckupRefusal>;
}
