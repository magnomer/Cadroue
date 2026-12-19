use alloc::{string::String, vec::Vec};

use cadroue_application::depot::contract::DepotTicket;
use cadroue_application::dock::contract::{DockPlacement, DockVerification};
use cadroue_application::job::contract::{JobExecution, JobStageResult};
use cadroue_application::mender::contract::MenderSalvageAnswer;
use cadroue_application::wharf::contract::{
    WharfCleanup, WharfItem, WharfPendingCleanup, WharfTarget,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::foreman) enum ForemanUnit {
    ForemanUnitPreparation,
    ForemanUnitOpening,
    ForemanUnitAllocation,
    ForemanUnitRegistration,
    ForemanUnitEncoding,
    ForemanUnitPlacement,
    ForemanUnitVerification,
    ForemanUnitSalvage,
    ForemanUnitSettlement,
    ForemanUnitClearance,
    ForemanUnitFailure,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::foreman) struct ForemanAttemptPlan {
    pub(in crate::foreman) foreman_attempt_suspension: bool,
    pub(in crate::foreman) foreman_retry_status: bool,
    pub(in crate::foreman) foreman_attempt_limit: u32,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(in crate::foreman) struct ForemanAttemptState {
    pub(in crate::foreman) foreman_attempt_work: [u8; 16],
    pub(in crate::foreman) foreman_attempt_count: u32,
    pub(in crate::foreman) foreman_attempt_index: usize,
    pub(in crate::foreman) foreman_attempt_mode: bool,
    pub(in crate::foreman) foreman_attempt_placement: Option<DockPlacement>,
    pub(in crate::foreman) foreman_attempt_stage: Option<JobStageResult>,
    pub(in crate::foreman) foreman_attempt_code: Option<i32>,
    pub(in crate::foreman) foreman_attempt_blockage: bool,
    pub(in crate::foreman) foreman_attempt_cancellation: bool,
    pub(in crate::foreman) foreman_attempt_cleanup: WharfCleanup,
    pub(in crate::foreman) foreman_attempt_verification: Option<DockVerification>,
    pub(in crate::foreman) foreman_attempt_salvage: Option<MenderSalvageAnswer>,
    pub(in crate::foreman) foreman_attempt_completion: bool,
    pub(in crate::foreman) foreman_attempt_settlement: Option<String>,
    pub(in crate::foreman) foreman_attempt_fault: Option<String>,
    pub(in crate::foreman) foreman_attempt_rejection: Option<String>,
    pub(in crate::foreman) foreman_attempt_leftover: Vec<WharfPendingCleanup>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::foreman) enum ForemanAttemptSignal {
    ForemanAttemptPlacement(DockPlacement),
    ForemanAttemptEncoding(JobStageResult),
    ForemanAttemptSuccess,
    ForemanAttemptVerification(DockVerification),
    ForemanAttemptSalvage(MenderSalvageAnswer),
    ForemanSettlementFailure(String),
    ForemanAttemptRefusal(String),
    ForemanAttemptRejection(String),
    ForemanAttemptCancellation,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::foreman) enum ForemanAttemptDecision {
    ForemanAttemptTurn(ForemanUnit),
    ForemanSettlementFailure(String),
    ForemanAttemptBlockage,
    ForemanPartialResult,
    ForemanAttemptCompletion,
    ForemanAttemptCancellation,
    ForemanAttemptFailure(String),
    ForemanAttemptRejection,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::foreman) struct ForemanAttemptSummary {
    pub(in crate::foreman) foreman_summary_decision: ForemanAttemptDecision,
    pub(in crate::foreman) foreman_summary_suspension: bool,
    pub(in crate::foreman) foreman_summary_fault: Option<String>,
    pub(in crate::foreman) foreman_summary_code: Option<i32>,
    pub(in crate::foreman) foreman_summary_output: String,
    pub(in crate::foreman) foreman_summary_leftover: Vec<WharfPendingCleanup>,
    pub(in crate::foreman) foreman_summary_ticket: DepotTicket,
}

#[derive(Clone, Debug, PartialEq)]
pub(in crate::foreman) struct ForemanAttemptOrder {
    pub(in crate::foreman) foreman_order_work: [u8; 16],
    pub(in crate::foreman) foreman_order_runner: [u8; 16],
    pub(in crate::foreman) foreman_order_probe: String,
    pub(in crate::foreman) foreman_order_encoder: String,
    pub(in crate::foreman) foreman_order_execution: JobExecution,
    pub(in crate::foreman) foreman_order_item: WharfItem,
    pub(in crate::foreman) foreman_order_target: WharfTarget,
    pub(in crate::foreman) foreman_order_ticket: DepotTicket,
    pub(in crate::foreman) foreman_order_repair: bool,
}
