use alloc::{string::String, vec::Vec};

use cadroue_application::depot::contract::{
    DepotFailure, DepotReceipt, DepotStoredSnapshot, DepotTicket, DepotTransition,
};
use cadroue_application::dock::contract::{DockPlacement, DockVerification};
use cadroue_application::job::contract::JobStageResult;
use cadroue_application::mender::contract::MenderSalvageAnswer;
use cadroue_application::wharf::contract::{
    WharfAllocation, WharfCleanup, WharfPendingCleanup, WharfPreparation, WharfRefusal, WharfStage,
};

use crate::foreman::contract::{
    ForemanAttemptDecision, ForemanAttemptOrder, ForemanAttemptPlan, ForemanAttemptSignal,
    ForemanAttemptState, ForemanAttemptSummary, ForemanSession,
};

pub(in crate::foreman) trait BosunPort {
    fn bosun_attempt_apply(
        &self,
        bosun_state: &mut ForemanAttemptState,
        bosun_signal: ForemanAttemptSignal,
    ) -> ForemanAttemptDecision;

    fn bosun_preparation_read(
        &self,
        bosun_session: &ForemanSession,
        bosun_order: &ForemanAttemptOrder,
        bosun_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Result<WharfPreparation, WharfRefusal>;

    fn bosun_allocation_read(
        &self,
        bosun_session: &ForemanSession,
        bosun_preparation: WharfPreparation,
    ) -> Result<(WharfAllocation, WharfCleanup), String>;

    fn bosun_attempt_clear(
        &self,
        bosun_session: &ForemanSession,
        bosun_cleanup: &WharfCleanup,
    ) -> Vec<WharfPendingCleanup>;

    fn bosun_snapshot_read(
        &self,
        bosun_session: &ForemanSession,
    ) -> Result<DepotStoredSnapshot, DepotFailure>;

    fn bosun_ticket_apply(
        &self,
        bosun_session: &ForemanSession,
        bosun_ticket: DepotTicket,
        bosun_transition: DepotTransition,
    ) -> Result<DepotReceipt, DepotFailure>;

    fn bosun_encoding_run(
        &self,
        bosun_session: &ForemanSession,
        bosun_order: &ForemanAttemptOrder,
        bosun_allocation: &WharfAllocation,
        bosun_cleanup: &mut WharfCleanup,
        bosun_cancellation: &(dyn Fn() -> bool + Send + Sync),
        bosun_progress: &mut dyn FnMut(WharfStage, &str),
    ) -> JobStageResult;

    fn bosun_repair_run(
        &self,
        bosun_session: &ForemanSession,
        bosun_order: &ForemanAttemptOrder,
        bosun_allocation: &WharfAllocation,
        bosun_cleanup: &mut WharfCleanup,
        bosun_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> JobStageResult;

    fn bosun_salvage_run(
        &self,
        bosun_session: &ForemanSession,
        bosun_order: &ForemanAttemptOrder,
        bosun_allocation: &WharfAllocation,
        bosun_stage: &JobStageResult,
        bosun_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> MenderSalvageAnswer;

    fn bosun_output_publish(
        &self,
        bosun_session: &ForemanSession,
        bosun_allocation: &WharfAllocation,
        bosun_cleanup: &mut WharfCleanup,
    ) -> DockPlacement;

    fn bosun_output_read(
        &self,
        bosun_session: &ForemanSession,
        bosun_path: &str,
    ) -> DockVerification;
}

pub(in crate::foreman) trait BosunContract {
    #[allow(clippy::too_many_arguments)]
    fn bosun_attempt_run<Relay: BosunPort>(
        &self,
        bosun_port: &Relay,
        bosun_session: &ForemanSession,
        bosun_plan: &ForemanAttemptPlan,
        bosun_state: &mut ForemanAttemptState,
        bosun_order: &ForemanAttemptOrder,
        bosun_cancellation: &(dyn Fn() -> bool + Send + Sync),
        bosun_progress: &mut dyn FnMut(WharfStage, &str, Option<f64>),
    ) -> ForemanAttemptSummary;
}
