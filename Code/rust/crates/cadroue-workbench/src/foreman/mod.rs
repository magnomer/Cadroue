mod action;
mod attempt;
mod bosun;
pub mod contract;
mod course;
mod dispatch;
mod runner;
mod session;
mod view;

use alloc::{string::String, sync::Arc, vec::Vec};

use cadroue_application::marshal::{MarshalEntrance, contract::MarshalContract};
use cadroue_application::wayfinder::contract::{WayfinderBinary, WayfinderContract as _};
use cadroue_application::{
    depot::contract::{
        DepotContract as Depot, DepotFailure, DepotReceipt, DepotStoredFact, DepotStoredRevision,
        DepotStoredSnapshot, DepotTicket, DepotTransition,
    },
    dock::contract::{DockContract as Dock, DockPlacement, DockVerification},
    job::contract::{JobContract as Job, JobExitReading, JobStageResult},
    mender::contract::{MenderContract as Mender, MenderSalvageAnswer},
    preference::contract::{PreferenceContract as Preference, PreferenceSnapshot},
    sentinel::contract::{SentinelContract as Sentinel, SentinelEvidence},
    supply::ApplicationSupply,
    wharf::contract::{
        WharfAllocation, WharfCleanup, WharfContract as Wharf, WharfPendingCleanup,
        WharfPreparation, WharfRefusal, WharfStage,
    },
};

use self::bosun::{
    BosunEntrance,
    contract::{BosunContract as _, BosunPort},
};
use self::course::ForemanBoardOrder;
pub use self::session::{ForemanDrain, ForemanSession};
use crate::foreman::contract::*;

pub struct ForemanEntrance;

macro_rules! foreman_route_run {
    ($(fn $foreman_method:ident($($foreman_input:ident: $foreman_type:ty),* $(,)?)
        $(-> $foreman_output:ty)? => $foreman_body:expr;)+) => {$(
        fn $foreman_method(&self, $($foreman_input: $foreman_type),*) $(-> $foreman_output)?
        { $foreman_body }
    )+};
}

impl ForemanContract for ForemanEntrance {
    foreman_route_run! {
        fn foreman_board_read(foreman: &ForemanSession) -> ForemanBoard =>
            view::foreman_board_build(foreman);
        fn foreman_snapshot_read(foreman: &ForemanSession) -> Vec<ForemanSnapshot> =>
            view::foreman_snapshots_build(foreman);
        fn foreman_status_read(foreman: &ForemanSession, foreman_id: [u8; 16])
            -> Option<ForemanStatus> => view::foreman_status_build(foreman, foreman_id);
        fn foreman_runner_read(foreman: &ForemanSession, foreman_tab: [u8; 16])
            -> Option<[u8; 16]> => session::foreman_runner_read(foreman, foreman_tab);
        fn foreman_tab_check(foreman: &ForemanSession, foreman_tab: [u8; 16]) -> bool =>
            session::foreman_tab_check(foreman, foreman_tab);
        fn foreman_summary_update(foreman: &mut ForemanSession) => foreman_summary_apply(foreman);
        fn foreman_drain_run(foreman: ForemanDrain) => {
            let _ = MarshalContract::marshal_drain_run(&foreman.foreman_drain_supply
                .marshal_entrance, &foreman.foreman_drain_list, 15000);
        };
        fn foreman_notices_remove(foreman: &mut ForemanSession) -> bool =>
            session::foreman_notices_remove(foreman);
        fn foreman_sharing_read(foreman: &ForemanSession) -> bool =>
            foreman_option_load(foreman).preference_list_sharing;
        fn foreman_drain_remove(foreman: &mut ForemanSession) -> ForemanDrain =>
            session::foreman_drain_prepare(foreman);
        fn foreman_create(foreman_supply: Arc<ApplicationSupply>, foreman_wake: ForemanWakePort)
            -> ForemanSession => {
            let foreman_option = Preference::preference_store_read(
                &foreman_supply.preference_entrance,
            ).map(|(foreman_item, _)| foreman_item.preference_snapshot).unwrap_or_default();
            session::foreman_create(foreman_option, Default::default(),
                foreman_supply, foreman_wake)
        };
        fn foreman_summary_load(foreman: &mut ForemanSession,
            depot_snapshot: Option<DepotStoredSnapshot>) => {
            foreman.foreman_summary = depot_snapshot.as_ref()
                .map(view::foreman_summary_build).unwrap_or_default();
        };
        fn foreman_station_attach(foreman: &mut ForemanSession, foreman_id: [u8; 16],
            foreman_tab: [u8; 16], foreman_runner: [u8; 16]) -> ForemanBoard => {
            foreman.foreman_option = foreman_option_load(foreman);
            session::foreman_attach_apply(foreman, foreman_id, foreman_tab, foreman_runner,
                foreman.foreman_option.preference_auto_activity)
        };
        fn foreman_station_detach(foreman: &mut ForemanSession, foreman_id: [u8; 16])
            -> ForemanBoard => {
            foreman.foreman_option = foreman_option_load(foreman);
            if let Some(foreman_token) = session::foreman_station_detach(foreman, foreman_id,
                foreman.foreman_option.preference_auto_activity) {
                dispatch::foreman_task_cancel(foreman, foreman_token);
            }
            foreman_summary_read(foreman);
            session::foreman_detach_finish(foreman, foreman_id)
        };
        fn foreman_runner_update(
            foreman: &mut ForemanSession, _foreman_id: [u8; 16], foreman_token: u64,
            foreman_notice: ForemanRunnerNotice) => {
            if matches!(&foreman_notice, ForemanRunnerNotice::ForemanStateNotice(_))
                && let Some(foreman_task) = dispatch::foreman_task_finish(foreman, foreman_token) {
                let _ = MarshalContract::marshal_task_clear(
                    &foreman.foreman_supply.marshal_entrance, foreman_task);
            }
            if let Some(foreman_id) = runner::foreman_runner_apply(
                foreman, foreman_token, foreman_notice) {
                dispatch::foreman_dispatch_record(foreman, foreman_id);
            }
        };
        fn foreman_control_apply(foreman: &mut ForemanSession, foreman_id: [u8; 16],
            foreman_action: ForemanAction) -> ForemanVerdict =>
            course::foreman_control_run(foreman, foreman_id, foreman_action);
    }
}

impl BosunPort for ForemanEntrance {
    foreman_route_run! {
        fn bosun_attempt_apply(
            bosun_state: &mut ForemanAttemptState, bosun_signal: ForemanAttemptSignal,
        ) -> ForemanAttemptDecision => attempt::foreman_attempt_apply(bosun_state, bosun_signal);
        fn bosun_preparation_read(bosun: &ForemanSession, bosun_order: &ForemanAttemptOrder,
            bosun_cancellation: &(dyn Fn() -> bool + Send + Sync))
            -> Result<WharfPreparation, WharfRefusal> => Wharf::wharf_preparation_read(
            &bosun.foreman_supply.wharf_entrance, &bosun_order.foreman_order_probe,
            &bosun_order.foreman_order_item, &bosun_order.foreman_order_target, bosun_cancellation);
        fn bosun_allocation_read(bosun: &ForemanSession, bosun_preparation: WharfPreparation)
            -> Result<(WharfAllocation, WharfCleanup), String> => {
            let bosun_wharf = &bosun.foreman_supply.wharf_entrance;
            let bosun_item = Wharf::wharf_allocation_read(bosun_wharf, bosun_preparation)?;
            let bosun_cleanup = Wharf::wharf_cleanup_create(bosun_wharf, &bosun_item);
            Ok((bosun_item, bosun_cleanup))
        };
        fn bosun_attempt_clear(bosun: &ForemanSession, bosun_cleanup: &WharfCleanup)
            -> Vec<WharfPendingCleanup> =>
            Wharf::wharf_attempt_clear(&bosun.foreman_supply.wharf_entrance, bosun_cleanup);
        fn bosun_snapshot_read(bosun: &ForemanSession)
            -> Result<DepotStoredSnapshot, DepotFailure> =>
            Depot::depot_snapshot_read(&bosun.foreman_supply.depot_entrance);
        fn bosun_ticket_apply(
            bosun: &ForemanSession, bosun_ticket: DepotTicket, bosun_transition: DepotTransition,
        ) -> Result<DepotReceipt, DepotFailure> => Depot::depot_transition_apply(
            &bosun.foreman_supply.depot_entrance, bosun_ticket, bosun_transition);
        fn bosun_encoding_run(bosun: &ForemanSession, bosun_order: &ForemanAttemptOrder,
            bosun_allocation: &WharfAllocation, bosun_cleanup: &mut WharfCleanup,
            bosun_cancellation: &(dyn Fn() -> bool + Send + Sync),
            bosun_progress: &mut dyn FnMut(WharfStage, &str)) -> JobStageResult =>
            Job::job_encoding_run(&bosun.foreman_supply.job_entrance,
                &bosun_order.foreman_order_encoder, &bosun_order.foreman_order_execution,
                bosun_allocation, bosun_cleanup, bosun_cancellation, bosun_progress);
        fn bosun_repair_run(bosun: &ForemanSession, bosun_order: &ForemanAttemptOrder,
            bosun_allocation: &WharfAllocation, bosun_cleanup: &mut WharfCleanup,
            bosun_cancellation: &(dyn Fn() -> bool + Send + Sync)) -> JobStageResult =>
            Mender::mender_repair_run(&bosun.foreman_supply.mender_entrance,
                &bosun_order.foreman_order_encoder, &bosun_order.foreman_order_probe,
                &bosun_order.foreman_order_execution, bosun_allocation,
                &bosun_order.foreman_order_item, bosun_cleanup, bosun_cancellation)
                .mender_repair_result;
        fn bosun_salvage_run(bosun: &ForemanSession, bosun_order: &ForemanAttemptOrder,
            bosun_allocation: &WharfAllocation, bosun_stage: &JobStageResult,
            bosun_cancellation: &(dyn Fn() -> bool + Send + Sync)) -> MenderSalvageAnswer =>
            Mender::mender_salvage_run(&bosun.foreman_supply.mender_entrance,
                &bosun_order.foreman_order_encoder, &bosun_order.foreman_order_probe,
                &bosun_order.foreman_order_execution, bosun_allocation, bosun_stage,
                bosun_cancellation);
        fn bosun_output_publish(bosun: &ForemanSession, bosun_allocation: &WharfAllocation,
            bosun_cleanup: &mut WharfCleanup) -> DockPlacement => Dock::dock_output_publish(
            &bosun.foreman_supply.dock_entrance, bosun_allocation, bosun_cleanup);
        fn bosun_output_read(bosun: &ForemanSession, bosun_path: &str) -> DockVerification =>
            Dock::dock_output_read(&bosun.foreman_supply.dock_entrance, bosun_path);
    }
}

fn foreman_attempt_run(
    foreman: &ForemanSession,
    foreman_order: &ForemanAttemptOrder,
    foreman_cancellation: &(dyn Fn() -> bool + Send + Sync),
    foreman_progress: &mut dyn FnMut(WharfStage, &str, Option<f64>),
) -> ForemanAttemptSummary {
    let foreman_plan = attempt::foreman_plan_create(&foreman_option_load(foreman));
    let mut foreman_state = attempt::foreman_attempt_create(foreman_order.foreman_order_work);
    let mut foreman_current = foreman_order.clone();
    loop {
        let foreman_summary = BosunEntrance.bosun_attempt_run(
            &ForemanEntrance,
            foreman,
            &foreman_plan,
            &mut foreman_state,
            &foreman_current,
            foreman_cancellation,
            foreman_progress,
        );
        let foreman_claim_flag = foreman_summary.foreman_summary_ticket.depot_generation
            != foreman_current.foreman_order_ticket.depot_generation
            || matches!(
                foreman_current.foreman_order_ticket.depot_owner,
                DepotStoredFact::DepotValue(_)
            );
        if foreman_cancellation()
            || !foreman_claim_flag
            || !attempt::foreman_retry_check(
                &foreman_plan,
                &foreman_state,
                &foreman_summary.foreman_summary_decision,
            )
        {
            return foreman_summary;
        }
        let Ok(foreman_receipt) = Depot::depot_transition_apply(
            &foreman.foreman_supply.depot_entrance,
            foreman_summary.foreman_summary_ticket,
            DepotTransition::DepotRestartAction,
        ) else {
            return foreman_summary;
        };
        foreman_current.foreman_order_ticket = foreman_receipt.depot_ticket;
        attempt::foreman_attempt_reset(&mut foreman_state);
    }
}

fn foreman_owners_run(foreman: &mut ForemanSession) -> Result<usize, ForemanFailure> {
    let foreman_snapshot = foreman_snapshot_load(foreman)?;
    let (mut foreman_revision, mut foreman_count) = (foreman_snapshot.depot_revision, 0usize);
    let foreman_sentinel = &foreman.foreman_supply.sentinel_entrance;
    for (foreman_ticket, foreman_identity) in view::foreman_owners_read(&foreman_snapshot) {
        if Sentinel::sentinel_instance_check(foreman_sentinel, foreman_identity)
            != SentinelEvidence::SentinelAbsence
        {
            continue;
        }
        match foreman_ticket_run(
            foreman,
            &mut foreman_revision,
            foreman_ticket,
            DepotTransition::DepotReleaseAction,
        ) {
            Ok(()) => foreman_count += 1,
            Err(DepotFailure::DepotConflict | DepotFailure::DepotUncertainty) => {}
            Err(foreman_error) => return Err(view::foreman_refusal_read(foreman_error)),
        }
    }
    if foreman_count > 0 {
        foreman_summary_read(foreman);
    }
    Ok(foreman_count)
}

fn foreman_ticket_run(
    foreman: &ForemanSession,
    foreman_revision: &mut DepotStoredRevision,
    mut foreman_ticket: DepotTicket,
    foreman_transition: DepotTransition,
) -> Result<(), DepotFailure> {
    foreman_ticket.depot_revision = *foreman_revision;
    *foreman_revision = Depot::depot_transition_apply(
        &foreman.foreman_supply.depot_entrance,
        foreman_ticket,
        foreman_transition,
    )?
    .depot_ticket
    .depot_revision;
    Ok(())
}

fn foreman_exit_read(foreman_code: i32) -> JobExitReading {
    cadroue_application::job::JobEntrance::job_exit_read(foreman_code)
}

fn foreman_snapshot_load(foreman: &ForemanSession) -> Result<DepotStoredSnapshot, ForemanFailure> {
    Depot::depot_snapshot_read(&foreman.foreman_supply.depot_entrance)
        .map_err(view::foreman_refusal_read)
}

fn foreman_option_load(foreman: &ForemanSession) -> PreferenceSnapshot {
    Preference::preference_store_read(&foreman.foreman_supply.preference_entrance)
        .map(|(foreman_version, _)| foreman_version.preference_snapshot)
        .unwrap_or_else(|_| foreman.foreman_option.clone())
}

fn foreman_summary_read(foreman: &mut ForemanSession) {
    if let Ok(foreman_snapshot) = foreman_snapshot_load(foreman) {
        foreman.foreman_summary = view::foreman_summary_build(&foreman_snapshot);
    }
}

fn foreman_option_apply(
    foreman: &mut ForemanSession,
    foreman_order: &ForemanBoardOrder,
) -> Result<(), ForemanFailure> {
    let foreman_unit = &foreman.foreman_supply.preference_entrance;
    let (mut foreman_version, _) = Preference::preference_store_read(foreman_unit)
        .map_err(|_| view::foreman_host_build("preference read failed"))?;
    if session::foreman_option_update(&mut foreman_version.preference_snapshot, foreman_order) {
        foreman.foreman_option = Preference::preference_store_save(
            foreman_unit,
            foreman_version.preference_revision,
            &foreman_version.preference_snapshot,
        )
        .map_err(|_| view::foreman_host_build("preference save failed"))?
        .preference_snapshot;
    }
    Ok(())
}

fn foreman_summary_apply(foreman: &mut ForemanSession) {
    let _ = foreman_owners_run(foreman);
    let foreman_snapshot = foreman_snapshot_load(foreman);
    if let Ok(ref foreman_data) = foreman_snapshot {
        foreman.foreman_summary = view::foreman_summary_build(foreman_data);
    }
    let foreman_answer =
        foreman_snapshot.map(|foreman_data| view::foreman_claim_read(&foreman_data));
    course::foreman_wake_prepare(foreman, &foreman_answer);
    if matches!(foreman_answer, Ok(true)) {
        dispatch::foreman_auto_start(foreman);
    }
    session::foreman_board_record(foreman, None);
}

fn foreman_dispatch_start(foreman: &mut ForemanSession, foreman_id: [u8; 16]) -> ForemanVerdict {
    foreman.foreman_option = foreman_option_load(foreman);
    let foreman_snapshot = match foreman_snapshot_load(foreman) {
        Ok(foreman_snapshot) => foreman_snapshot,
        Err(foreman_error) => return ForemanVerdict::ForemanFailure(foreman_error),
    };
    let Some(mut foreman_order) =
        dispatch::foreman_work_select(foreman, foreman_id, foreman_snapshot)
    else {
        return ForemanVerdict::ForemanAcceptance;
    };
    let foreman_token = session::foreman_token_create(foreman);
    let foreman_supply = &foreman.foreman_supply;
    let foreman_unit = &foreman_supply.wayfinder_entrance;
    let foreman_folder = &foreman.foreman_option.preference_media_folder;
    let foreman_binary_read =
        |foreman_kind| foreman_unit.wayfinder_binary_resolve(foreman_folder, foreman_kind);
    let (Some(foreman_encoder), Some(foreman_probe)) = (
        foreman_binary_read(WayfinderBinary::WayfinderBinaryEncoder),
        foreman_binary_read(WayfinderBinary::WayfinderBinaryProbe),
    ) else {
        return ForemanVerdict::ForemanFailure(view::foreman_host_build(
            "Media tools are unavailable. Check the media tools folder and retry.",
        ));
    };
    let foreman_path = &foreman_order.foreman_order_item.wharf_output_path;
    let foreman_stem = foreman_unit.wayfinder_stem_read(foreman_path);
    let foreman_extension = foreman_unit
        .wayfinder_extension_read(foreman_path)
        .unwrap_or_default();
    dispatch::foreman_order_prepare(
        &mut foreman_order,
        foreman_stem,
        foreman_extension,
        foreman_encoder,
        foreman_probe,
    );
    let foreman_ticket = foreman_order.foreman_order_ticket;
    let (foreman_worker, foreman_delivery, foreman_halt) =
        dispatch::foreman_task_create(foreman, foreman_id, foreman_token);
    let foreman_cancellation = Arc::clone(&foreman_halt);
    match MarshalEntrance::marshal_task_start(
        &foreman_supply.marshal_entrance,
        Default::default(),
        move |_| {
            Some(dispatch::foreman_task_run(
                foreman_worker,
                foreman_id,
                foreman_token,
                foreman_order,
                foreman_cancellation,
            ))
        },
        Some(foreman_delivery),
    ) {
        Ok(foreman_task) => {
            let foreman_work = foreman_ticket.depot_work;
            dispatch::foreman_task_record(
                foreman,
                foreman_token,
                foreman_task,
                foreman_halt,
                foreman_ticket,
            );
            dispatch::foreman_dispatch_apply(foreman, foreman_id, foreman_token, foreman_work);
            ForemanVerdict::ForemanAcceptance
        }
        Err(foreman_error) => {
            ForemanVerdict::ForemanFailure(ForemanFailure::ForemanFailureHost(foreman_error))
        }
    }
}
