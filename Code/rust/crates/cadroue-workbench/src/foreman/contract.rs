mod foreman_plan;

use alloc::{string::String, sync::Arc, vec::Vec};
use cadroue_application::depot::contract::DepotStoredSnapshot;
use cadroue_application::supply::ApplicationSupply;

pub(in crate::foreman) use self::foreman_plan::{
    ForemanAttemptDecision, ForemanAttemptOrder, ForemanAttemptPlan, ForemanAttemptSignal,
    ForemanAttemptState, ForemanAttemptSummary, ForemanUnit,
};
pub use crate::foreman::{ForemanDrain, ForemanSession};
pub type ForemanWakePort = Arc<dyn Fn([u8; 16], u64, ForemanRunnerNotice) + Send + Sync>;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ForemanStage {
    #[default]
    ForemanStageAbsence,
    ForemanStageEncoding,
    ForemanStageExtract,
    ForemanStageAnalysis,
    ForemanStageTreatment,
    ForemanStageMultiplex,
    ForemanStageDuplicate,
    ForemanStageVerification,
    ForemanStageRepair,
    ForemanStagePass,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForemanStation {
    pub foreman_station_id: [u8; 16],
    pub foreman_station_tab: Option<[u8; 16]>,
    pub foreman_station_runner: [u8; 16],
    pub foreman_station_respite: bool,
    pub foreman_station_running: bool,
    pub foreman_station_suspension: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ForemanBoard {
    pub foreman_board_stations: Vec<ForemanStation>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ForemanSnapshot {
    pub foreman_snapshot_work: [u8; 16],
    pub foreman_snapshot_output: String,
    pub foreman_snapshot_stage: ForemanStage,
    pub foreman_snapshot_ordinal: usize,
    pub foreman_snapshot_stages: usize,
    pub foreman_snapshot_fraction: f64,
    pub foreman_snapshot_message: String,
    pub foreman_snapshot_suspension: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ForemanRefusal {
    ForemanRefusalName,
    ForemanRefusalEncoding,
    ForemanRefusalSheet,
    ForemanRefusalConflict,
    ForemanRefusalContention,
    ForemanRefusalOccupancy,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForemanReversal {
    pub foreman_reversal_origin: String,
    pub foreman_reversal_reverse: String,
    pub foreman_reversal_discharge: Option<ForemanRefusal>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ForemanClaimReason {
    ForemanClaimRefusal(ForemanRefusal),
    ForemanClaimReversal(ForemanReversal),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ForemanReleaseReason {
    ForemanReleaseRefusal(ForemanRefusal),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ForemanCause {
    ForemanClaimCause(ForemanClaimReason),
    ForemanPreviewCause(ForemanRefusal),
    ForemanReleaseCause(ForemanReleaseReason),
    ForemanSettlementCause(String),
    ForemanExecutionCause(String),
    ForemanCleanupCause(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForemanExit {
    pub foreman_exit_code: i32,
    pub foreman_exit_key: String,
    pub foreman_exit_symbol: Option<String>,
    pub foreman_exit_visibility: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForemanFault {
    pub foreman_fault_cause: ForemanCause,
    pub foreman_fault_aftermath: Option<ForemanReleaseReason>,
    pub foreman_fault_exit: Option<ForemanExit>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ForemanCaution {
    ForemanCautionRespite,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ForemanStatus {
    pub foreman_status_station: [u8; 16],
    pub foreman_status_tab: Option<[u8; 16]>,
    pub foreman_status_index: usize,
    pub foreman_status_stations: usize,
    pub foreman_status_availability: bool,
    pub foreman_status_total: usize,
    pub foreman_status_completion: usize,
    pub foreman_status_success: usize,
    pub foreman_status_remainder: usize,
    pub foreman_status_backlog: usize,
    pub foreman_status_running: bool,
    pub foreman_status_respite: bool,
    pub foreman_status_suspension: bool,
    pub foreman_status_automation: bool,
    pub foreman_status_jobs: Vec<ForemanSnapshot>,
    pub foreman_status_fault: Option<ForemanFault>,
    pub foreman_status_caution: Option<ForemanCaution>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ForemanItemRemoval {
    ForemanItemDeletion,
    ForemanItemHold,
    ForemanItemBlockage,
    ForemanItemAbsence,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ForemanRemovalTally {
    pub foreman_removal_total: usize,
    pub foreman_removal_deletion: usize,
    pub foreman_removal_hold: usize,
    pub foreman_removal_blockage: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ForemanAction {
    ForemanStartAction,
    ForemanPauseAction,
    ForemanStopAction,
    ForemanCancelAction {
        foreman_action_stamp: Option<u64>,
    },
    ForemanDeleteAction {
        foreman_action_confirmation: bool,
    },
    ForemanSetAction {
        foreman_action_flag: bool,
    },
    ForemanClearAction {
        foreman_action_confirmation: bool,
    },
    ForemanRemoveAction {
        foreman_action_list: Vec<[u8; 16]>,
    },
    ForemanBatchAction {
        foreman_action_list: Vec<[u8; 16]>,
        foreman_action_confirmation: bool,
    },
    ForemanRetryAction {
        foreman_action_list: Vec<[u8; 16]>,
    },
    ForemanRecallAction {
        foreman_action_backlog: Vec<[u8; 16]>,
        foreman_action_running: Vec<[u8; 16]>,
    },
    ForemanSharingAction {
        foreman_action_flag: bool,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ForemanPrompt {
    ForemanCancelPrompt {
        foreman_prompt_name: Option<String>,
        foreman_prompt_count: usize,
        foreman_prompt_stamp: u64,
    },
    ForemanDeletePrompt {
        foreman_prompt_activity: bool,
    },
    ForemanClearancePrompt,
    ForemanBatchPrompt {
        foreman_prompt_count: usize,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ForemanVerdict {
    ForemanAcceptance,
    ForemanConfirmation(ForemanPrompt),
    ForemanAdvisory(ForemanRemovalTally),
    ForemanFailure(ForemanFailure),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ForemanFailure {
    ForemanFailureHost(String),
    ForemanFailureRefusal(ForemanRefusal),
    ForemanFailureStation,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForemanRunnerState {
    pub foreman_state_running: bool,
    pub foreman_state_respite: bool,
    pub foreman_state_item: Option<[u8; 16]>,
    pub foreman_state_fault: Option<ForemanFault>,
    pub foreman_state_output: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ForemanAdvance {
    pub foreman_advance_work: [u8; 16],
    pub foreman_advance_stage: ForemanStage,
    pub foreman_advance_fraction: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ForemanRunnerNotice {
    ForemanStateNotice(ForemanRunnerState),
    ForemanRunningNotice([u8; 16]),
    ForemanAdvanceNotice(ForemanAdvance),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct ForemanWorkRow {
    pub(super) foreman_row_work: [u8; 16],
    pub(super) foreman_row_runner: [u8; 16],
    pub(super) foreman_row_output: String,
    pub(super) foreman_row_stage: ForemanStage,
    pub(super) foreman_row_fraction: f64,
    pub(super) foreman_row_message: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct ForemanSummary {
    pub(super) foreman_summary_availability: bool,
    pub(super) foreman_summary_total: usize,
    pub(super) foreman_summary_completion: usize,
    pub(super) foreman_summary_success: usize,
    pub(super) foreman_summary_remainder: usize,
    pub(super) foreman_summary_backlog: usize,
    pub(super) foreman_summary_running: Vec<ForemanWorkRow>,
}

pub trait ForemanContract {
    fn foreman_create(
        &self,
        foreman_supply: Arc<ApplicationSupply>,
        foreman_wake: ForemanWakePort,
    ) -> ForemanSession;
    fn foreman_board_read(&self, foreman_session: &ForemanSession) -> ForemanBoard;
    fn foreman_snapshot_read(&self, foreman_session: &ForemanSession) -> Vec<ForemanSnapshot>;
    fn foreman_status_read(
        &self,
        foreman_session: &ForemanSession,
        foreman_station: [u8; 16],
    ) -> Option<ForemanStatus>;
    fn foreman_station_attach(
        &self,
        foreman_session: &mut ForemanSession,
        foreman_station: [u8; 16],
        foreman_tab: [u8; 16],
        foreman_runner: [u8; 16],
    ) -> ForemanBoard;
    fn foreman_station_detach(
        &self,
        foreman_session: &mut ForemanSession,
        foreman_station: [u8; 16],
    ) -> ForemanBoard;
    fn foreman_runner_read(
        &self,
        foreman_session: &ForemanSession,
        foreman_tab: [u8; 16],
    ) -> Option<[u8; 16]>;
    fn foreman_tab_check(&self, foreman_session: &ForemanSession, foreman_tab: [u8; 16]) -> bool;
    fn foreman_sharing_read(&self, foreman_session: &ForemanSession) -> bool;
    fn foreman_control_apply(
        &self,
        foreman_session: &mut ForemanSession,
        foreman_station: [u8; 16],
        foreman_action: ForemanAction,
    ) -> ForemanVerdict;
    fn foreman_summary_load(
        &self,
        foreman_session: &mut ForemanSession,
        depot_snapshot: Option<DepotStoredSnapshot>,
    );
    fn foreman_summary_update(&self, foreman_session: &mut ForemanSession);
    fn foreman_drain_remove(&self, foreman_session: &mut ForemanSession) -> ForemanDrain;
    fn foreman_drain_run(&self, foreman_drain: ForemanDrain);
    fn foreman_runner_update(
        &self,
        foreman_session: &mut ForemanSession,
        foreman_station: [u8; 16],
        foreman_token: u64,
        foreman_notice: ForemanRunnerNotice,
    );
    fn foreman_notices_remove(&self, foreman_session: &mut ForemanSession) -> bool;
}
