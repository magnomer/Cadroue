use crate::marshal::contract::{MarshalStatus, MarshalToken, MarshalWake};
use alloc::{string::String, sync::Arc, vec::Vec};
use core::sync::atomic::AtomicBool;

use crate::job::contract::{JobExecution, JobStageResult};
use crate::wharf::contract::{WharfAllocation, WharfCleanup, WharfItem};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum MenderKind {
    MenderKindContainer,
    MenderKindTruncation,
    MenderKindTransport,
    MenderKindMetadata,
    MenderKindIndex,
    MenderKindFraming,
    MenderKindConfiguration,
    MenderKindTiming,
    MenderSecondaryKind,
    MenderSliceKind,
    MenderCodedKind,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenderRecovery {
    MenderFullRestoration,
    MenderPrefixRestoration,
    MenderDerivedRestoration,
    MenderLossyRestoration,
    MenderUnresolvedRestoration,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenderPreservation {
    MenderExactPreservation,
    MenderPreservationPacket,
    MenderCodedPreservation,
    MenderPreservationLoss,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenderProof {
    MenderProofByte(u64),
    MenderProofStream(u32),
    MenderProofCount(u32, u32),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MenderFinding {
    pub mender_finding_kind: MenderKind,
    pub mender_finding_restoration: MenderRecovery,
    pub mender_finding_preservation: MenderPreservation,
    pub mender_finding_proof: Vec<MenderProof>,
    pub mender_finding_evidence: String,
    pub mender_finding_prefix: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MenderScanOrder {
    pub mender_scan_encoder: String,
    pub mender_scan_probe: String,
    pub mender_scan_path: String,
    pub mender_scan_force: bool,
    pub mender_scan_kinds: Vec<MenderKind>,
    pub mender_scan_duration: f64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MenderScanRefusal {
    MenderScanCancellation,
    MenderScanFailure(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MenderScanAnswer {
    pub mender_scan_findings: Vec<MenderFinding>,
    pub mender_scan_storage: bool,
    pub mender_save_failure: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MenderSummary {
    pub mender_repair_result: JobStageResult,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MenderSalvageAnswer {
    MenderSalvageCompletion(Vec<String>),
    MenderSalvageInterruption(Vec<String>, JobStageResult),
}

pub type MenderScanWake = MarshalWake<Result<MenderScanAnswer, MenderScanRefusal>>;

pub trait MenderContract {
    fn mender_finding_read(
        &self,
        mender_path: &str,
        mender_duration: f64,
        mender_kinds: &[MenderKind],
    ) -> Option<Vec<MenderFinding>>;

    fn mender_drain_run(
        &self,
        mender_token_list: &[MarshalToken],
        mender_timeout: u64,
    ) -> Vec<MarshalStatus>;

    fn mender_finding_scan(
        &self,
        mender_order: MenderScanOrder,
        mender_cancellation: Arc<AtomicBool>,
        mender_progress: Arc<dyn Fn(f64) + Send + Sync>,
        mender_wake: MenderScanWake,
    ) -> Result<MarshalToken, String>;

    #[expect(
        clippy::too_many_arguments,
        reason = "repair takes paths, execution, allocation, source, cleanup, cancel"
    )]
    fn mender_repair_run(
        &self,
        mender_encoder: &str,
        mender_probe: &str,
        mender_execution: &JobExecution,
        mender_allocation: &WharfAllocation,
        mender_source: &WharfItem,
        mender_cleanup: &mut WharfCleanup,
        mender_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> MenderSummary;

    fn mender_salvage_run(
        &self,
        mender_encoder: &str,
        mender_probe: &str,
        mender_execution: &JobExecution,
        mender_allocation: &WharfAllocation,
        mender_result: &JobStageResult,
        mender_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> MenderSalvageAnswer;
}
