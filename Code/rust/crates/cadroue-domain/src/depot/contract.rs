use crate::waybill::contract::{WaybillItem, WaybillMoment};
use alloc::{string::String, vec::Vec};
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
pub struct DepotRevision {
    pub depot_workspace: [u8; 16],
    pub depot_epoch: [u8; 16],
    pub depot_number: Option<NonZeroU64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DepotFact<Value> {
    DepotUnknownState,
    DepotAbsence,
    DepotValue(Value),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DepotPriority {
    DepotStandardPriority,
    DepotHighPriority,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DepotTarget {
    DepotTargetAbsence,
    DepotTargetEnding,
    DepotTargetTab([u8; 16]),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DepotRelay {
    pub depot_identity: [u8; 16],
    pub depot_target: DepotTarget,
    pub depot_process: DepotFact<i32>,
    pub depot_stamp: DepotFact<i64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DepotOwner {
    pub depot_runner: [u8; 16],
    pub depot_process: i32,
    pub depot_creation: u64,
    pub depot_renewal: WaybillMoment,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DepotPhase {
    DepotStartup,
    DepotEncoding,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DepotMeasurement {
    pub depot_completion: bool,
    pub depot_keyframe: DepotFact<f64>,
    pub depot_loudness: DepotFact<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DepotEntry {
    pub depot_item: WaybillItem,
    pub depot_partition: [u8; 16],
    pub depot_admission: NonZeroU64,
    pub depot_tab: DepotFact<[u8; 16]>,
    pub depot_title: DepotFact<String>,
    pub depot_priority: DepotFact<DepotPriority>,
    pub depot_stage: DepotFact<[u8; 16]>,
    pub depot_relay: DepotFact<DepotRelay>,
    pub depot_owner: DepotFact<DepotOwner>,
    pub depot_generation: u64,
    pub depot_attempt: DepotFact<u32>,
    pub depot_phase: DepotFact<DepotPhase>,
    pub depot_merge_seconds: DepotFact<f64>,
    pub depot_source_fact: DepotFact<DepotMeasurement>,
    pub depot_output_fact: DepotFact<DepotMeasurement>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DepotSnapshot {
    pub depot_revision: DepotRevision,
    pub depot_list: Vec<DepotEntry>,
}

pub trait DepotStoragePort: Send + Sync {
    fn depot_prepare(&self) -> Result<(), DepotFailure>;

    fn depot_snapshot_load(&self) -> Result<DepotSnapshot, DepotFailure>;

    fn depot_snapshot_replace(
        &self,
        depot_expected_revision: DepotRevision,
        depot_candidate: &DepotSnapshot,
    ) -> Result<(), DepotFailure>;

    fn depot_file_exist(&self, depot_path: &str) -> bool;

    fn depot_file_measure(&self, depot_path: &str) -> Option<u64>;

    fn depot_folder_prepare(&self, depot_folder: &str) -> Result<(), String>;

    fn depot_folder_claim(&self, depot_folder: &str) -> Result<(), String>;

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

pub trait DepotContract {
    fn depot_revision_create(depot_revision: DepotRevision) -> Result<DepotRevision, DepotFailure>;

    fn depot_snapshot_check(depot_snapshot: &DepotSnapshot) -> Result<(), DepotFailure>;

    fn depot_replacement_check(
        depot_current: &DepotSnapshot,
        depot_expected_revision: DepotRevision,
        depot_candidate: &DepotSnapshot,
    ) -> Result<(), DepotFailure>;

    fn depot_path_check(depot_path: &str) -> Result<(), String>;
}
