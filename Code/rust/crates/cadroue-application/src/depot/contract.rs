use crate::marshal::contract::{MarshalStatus, MarshalToken};
use crate::wharf::contract::{
    WharfItem, WharfItemOrder, WharfMedia, WharfMergeMeasurement, WharfMoment, WharfStage,
};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};
use core::num::NonZeroU64;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DepotFailure {
    DepotConflict,
    DepotCorruption,
    DepotUnavailability,
    DepotUncertainty,
    DepotExhaustion,
    DepotRefusal,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DepotStoredRevision {
    pub depot_workspace: [u8; 16],
    pub depot_epoch: [u8; 16],
    pub depot_number: Option<NonZeroU64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DepotStoredFact<Value> {
    DepotUnknownState,
    DepotAbsence,
    DepotValue(Value),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DepotStoredPriority {
    DepotStandardPriority,
    DepotHighPriority,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DepotStoredTarget {
    DepotTargetAbsence,
    DepotTargetEnding,
    DepotTargetTab([u8; 16]),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DepotStoredRelay {
    pub depot_identity: [u8; 16],
    pub depot_target: DepotStoredTarget,
    pub depot_process: DepotStoredFact<i32>,
    pub depot_stamp: DepotStoredFact<i64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DepotStoredOwner {
    pub depot_runner: [u8; 16],
    pub depot_process: i32,
    pub depot_creation: u64,
    pub depot_renewal: WharfMoment,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DepotStoredPhase {
    DepotStartup,
    DepotEncoding,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DepotStoredMeasurement {
    pub depot_completion: bool,
    pub depot_keyframe: DepotStoredFact<f64>,
    pub depot_loudness: DepotStoredFact<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DepotStoredEntry {
    pub depot_item: WharfItem,
    pub depot_partition: [u8; 16],
    pub depot_admission: NonZeroU64,
    pub depot_owner: DepotStoredFact<DepotStoredOwner>,
    pub depot_generation: u64,
    pub depot_metadata: DepotMetadata,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DepotMetadata {
    pub depot_tab: DepotStoredFact<[u8; 16]>,
    pub depot_title: DepotStoredFact<String>,
    pub depot_priority: DepotStoredFact<DepotStoredPriority>,
    pub depot_stage: DepotStoredFact<[u8; 16]>,
    pub depot_relay: DepotStoredFact<DepotStoredRelay>,
    pub depot_attempt: DepotStoredFact<u32>,
    pub depot_phase: DepotStoredFact<DepotStoredPhase>,
    pub depot_merge_seconds: DepotStoredFact<f64>,
    pub depot_source_fact: DepotStoredFact<DepotStoredMeasurement>,
    pub depot_output_fact: DepotStoredFact<DepotStoredMeasurement>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DepotStoredSnapshot {
    pub depot_revision: DepotStoredRevision,
    pub depot_list: Vec<DepotStoredEntry>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DepotTicket {
    pub depot_revision: DepotStoredRevision,
    pub depot_partition: [u8; 16],
    pub depot_work: [u8; 16],
    pub depot_admission: NonZeroU64,
    pub depot_generation: u64,
    pub depot_owner: DepotStoredFact<DepotStoredOwner>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DepotReceipt {
    pub depot_exclusions: BTreeSet<String>,
    pub depot_ticket: DepotTicket,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DepotOutcome {
    DepotCompletionResult,
    DepotPartialResult,
    DepotUnresolvedResult,
    DepotFailureResult,
    DepotBlockageResult,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DepotProgress {
    pub depot_stage: WharfStage,
    pub depot_fraction: f64,
    pub depot_message: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DepotSettlement {
    pub depot_outcome: DepotOutcome,
    pub depot_progress: DepotProgress,
    pub depot_bytes: Option<i64>,
    pub depot_media: Option<WharfMedia>,
    pub depot_code: Option<i32>,
    pub depot_publication: Option<(String, String)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DepotTransition {
    DepotClaimAction {
        depot_runner: [u8; 16],
        depot_measurement: Option<WharfMergeMeasurement>,
    },
    DepotRenewalAction(String),
    DepotReleaseAction,
    DepotSettlementAction(DepotSettlement),
    DepotRejectionAction(DepotProgress),
    DepotCancellationAction,
    DepotRemovalAction,
    DepotRestartAction,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DepotSealTable {
    pub depot_seal_batch: BTreeSet<[u8; 16]>,
    pub depot_seal_source: BTreeMap<[u8; 16], BTreeSet<String>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DepotWorkEntry {
    pub depot_entry_ordinal: usize,
    pub depot_entry_path: String,
    pub depot_entry_batch: [u8; 16],
    pub depot_entry_seal: bool,
    pub depot_entry_order: Option<WharfItemOrder>,
    pub depot_entry_metadata: DepotMetadata,
    pub depot_entry_group: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DepotWorkOrder {
    pub depot_order_origin: [u8; 16],
    pub depot_order_seal: bool,
    pub depot_order_entirety: bool,
    pub depot_order_entries: Vec<DepotWorkEntry>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DepotRowState {
    DepotRowAcceptance,
    DepotRowSeal,
    DepotRowSibling,
    DepotRowAbsence,
    DepotRowVacancy,
    DepotRowDestination(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DepotWorkRow {
    pub depot_row_ordinal: usize,
    pub depot_row_path: String,
    pub depot_row_group: Option<alloc::sync::Arc<str>>,
    pub depot_row_state: DepotRowState,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DepotWorkEnding {
    DepotEndingCompletion,
    DepotEndingCancellation,
    DepotEndingFailure(DepotFailure),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DepotWorkResult {
    pub depot_result_rows: Vec<DepotWorkRow>,
    pub depot_result_ending: DepotWorkEnding,
}

pub trait DepotContract {
    fn depot_work_run(
        &self,
        depot_order: DepotWorkOrder,
        depot_cancellation: &core::sync::atomic::AtomicBool,
    ) -> DepotWorkResult;

    fn depot_work_cancel(&self, depot_token: MarshalToken) -> MarshalStatus;

    fn depot_drain_run(
        &self,
        depot_token_list: &[MarshalToken],
        depot_timeout: u64,
    ) -> Vec<MarshalStatus>;

    fn depot_prepare(&self) -> Result<(), DepotFailure>;

    fn depot_moment_read(&self) -> Result<WharfMoment, DepotFailure>;

    fn depot_transition_apply(
        &self,
        depot_ticket: DepotTicket,
        depot_transition: DepotTransition,
    ) -> Result<DepotReceipt, DepotFailure>;

    fn depot_seals_read(&self) -> Result<DepotSealTable, DepotFailure>;

    fn depot_snapshot_read(&self) -> Result<DepotStoredSnapshot, DepotFailure>;

    fn depot_file_exist(&self, depot_path: &str) -> bool;

    fn depot_file_measure(&self, depot_path: &str) -> Option<u64>;

    fn depot_folder_prepare(&self, depot_folder: &str) -> Result<(), String>;

    fn depot_file_claim(&self, depot_path: &str) -> Result<bool, String>;

    fn depot_file_write(&self, depot_path: &str, depot_bytes: &[u8]) -> Result<(), String>;

    fn depot_file_copy(&self, depot_source: &str, depot_target: &str) -> Result<(), String>;

    fn depot_file_move(
        &self,
        depot_source: &str,
        depot_target: &str,
        depot_replacement: bool,
    ) -> Result<(), String>;

    fn depot_file_remove(&self, depot_path: &str) -> Result<(), String>;

    fn depot_folder_clear(&self, depot_folder: &str) -> Result<(), String>;
}
