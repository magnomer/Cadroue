use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use cadroue_application::diary::contract::DiaryExit;

use crate::atelier::contract::{
    AtelierCell, AtelierContract as _, AtelierDeferral, AtelierGate, AtelierNotice,
    AtelierNoticePort, AtelierRack, AtelierSession, AtelierWake, AtelierWakeRelay,
    AtelierWakeSummary, WatchmanWakeEvent,
};
use crate::cantle::contract::{CantleDraft, CantleEdit, CantleRefusal};
use crate::chandler::contract::ChandlerWake;
use crate::footage::contract::{FootageSession, FootageTab, FootageWake};
use crate::foreman::contract::{ForemanCause, ForemanRunnerNotice};
use crate::preference::contract::PreferenceStartupStatus;
use crate::roundsman::contract::RoundsmanWake;
use crate::sortie::contract::SortieRack;
use crate::watchman::contract::WatchmanNotice;

pub(super) fn cantle_draft_build(footage_part: &FootageTab) -> Option<CantleDraft> {
    let (_, footage_observation) = footage_part.footage_tab_facts.as_ref()?;
    Some(CantleDraft {
        cantle_draft_duration: footage_observation.footage_observation_duration?,
        cantle_draft_pieces: Vec::new(),
    })
}

pub(super) fn sortie_rack_read<'rack>(
    atelier_work: &'rack AtelierSession,
    sortie_tab: [u8; 16],
    sortie_source: Option<&'rack str>,
) -> SortieRack<'rack> {
    SortieRack {
        sortie_source,
        sortie_cantle: atelier_work.atelier_cantle.get(&sortie_tab),
        sortie_regimen: &atelier_work.atelier_rack.atelier_regimen,
        sortie_itinerary: &atelier_work.atelier_rack.atelier_itinerary,
        sortie_salve: atelier_work.salve_session.as_ref(),
    }
}

type AtelierWakePort<Report> = Arc<dyn Fn([u8; 16], u64, Report) + Send + Sync>;

pub(super) fn atelier_relay_build<Report: 'static>(
    atelier_wake: &Option<AtelierWakeRelay>,
    atelier_variant: fn([u8; 16], u64, Report) -> AtelierWake,
) -> Option<AtelierWakePort<Report>> {
    let atelier_relay = Arc::clone(atelier_wake.as_ref()?);
    Some(Arc::new(move |atelier_tab, atelier_key, atelier_data| {
        atelier_relay(atelier_variant(atelier_tab, atelier_key, atelier_data));
    }))
}

pub(super) fn atelier_relay_create<Report: 'static>(
    atelier_wake: &Option<AtelierWakeRelay>,
    atelier_variant: fn([u8; 16], u64, Report) -> AtelierWake,
) -> AtelierWakePort<Report> {
    atelier_relay_build(atelier_wake, atelier_variant).unwrap_or_else(|| Arc::new(|_, _, _| {}))
}

pub(super) fn atelier_stall_read(
    atelier_rack: &AtelierRack,
    atelier_tab: [u8; 16],
) -> Option<&FootageSession> {
    atelier_stall_select(&atelier_rack.atelier_stall_list, atelier_tab)
}

pub(super) fn atelier_stall_select(
    atelier_list: &[([u8; 16], FootageSession)],
    atelier_tab: [u8; 16],
) -> Option<&FootageSession> {
    atelier_list
        .iter()
        .find(|(atelier_key, _)| *atelier_key == atelier_tab)
        .map(|(_, footage_session)| footage_session)
}

pub(super) fn atelier_stall_remove(
    atelier_rack: &mut AtelierRack,
    atelier_tab: [u8; 16],
) -> Option<FootageSession> {
    let atelier_index = atelier_rack
        .atelier_stall_list
        .iter()
        .position(|(atelier_key, _)| *atelier_key == atelier_tab)?;
    Some(atelier_rack.atelier_stall_list.remove(atelier_index).1)
}

pub(super) fn atelier_stall_seek(
    atelier_rack: &mut AtelierRack,
    atelier_tab: [u8; 16],
) -> Option<&mut FootageSession> {
    atelier_rack
        .atelier_stall_list
        .iter_mut()
        .find(|(atelier_key, _)| *atelier_key == atelier_tab)
        .map(|(_, footage_session)| footage_session)
}

pub(super) fn atelier_create() -> AtelierCell {
    AtelierCell {
        atelier_occupancy: AtomicBool::new(false),
    }
}

pub(super) fn atelier_deferral_create() -> AtelierDeferral {
    AtelierDeferral {
        atelier_wake_list: Vec::new(),
    }
}

pub(super) fn atelier_wake_record(
    atelier_deferral: &mut AtelierDeferral,
    atelier_wake: AtelierWake,
) {
    atelier_deferral.atelier_wake_list.push(atelier_wake);
}

pub(super) fn atelier_wake_filter(
    atelier_wake: AtelierWake,
    atelier_summary: &mut AtelierWakeSummary,
) -> Option<AtelierWake> {
    atelier_summary.atelier_wake_count += 1;
    match atelier_wake {
        AtelierWake::SortieWake(sortie_tab, sortie_batch, sortie_key) => {
            atelier_summary
                .atelier_notice_list
                .push(AtelierNotice::AtelierNoticeBatch(
                    sortie_tab,
                    sortie_batch,
                    sortie_key,
                ));
            None
        }
        atelier_item => Some(atelier_item),
    }
}

pub(super) fn watchman_edit_match(
    atelier_work: &AtelierSession,
    atelier_notice: &mut AtelierNotice,
) -> Option<([u8; 16], CantleEdit<'static>)> {
    let AtelierNotice::WatchmanWakeNotice(
        watchman_tab,
        WatchmanWakeEvent::WatchmanWakeCompletion(watchman_opening, watchman_pieces),
    ) = atelier_notice
    else {
        return None;
    };
    if super::AtelierEntrance.atelier_opening_read(&atelier_work.atelier_rack, *watchman_tab)
        != Some(*watchman_opening)
    {
        *atelier_notice = AtelierNotice::WatchmanWakeNotice(
            *watchman_tab,
            WatchmanWakeEvent::WatchmanWakeCancellation(*watchman_opening),
        );
        return None;
    }
    Some((
        *watchman_tab,
        CantleEdit::CantleEditDetection(core::mem::take(watchman_pieces)),
    ))
}

pub(super) fn watchman_result_apply(
    atelier_notice: &mut AtelierNotice,
    watchman_tab: [u8; 16],
    watchman_detail: CantleRefusal,
) {
    if let AtelierNotice::WatchmanWakeNotice(
        _,
        WatchmanWakeEvent::WatchmanWakeCompletion(watchman_opening, _),
    ) = atelier_notice
    {
        let watchman_event = match watchman_detail {
            CantleRefusal::CantleRefusalCeiling => {
                WatchmanWakeEvent::WatchmanWakeCeiling(*watchman_opening)
            }
            _ => WatchmanWakeEvent::WatchmanWakeFailure(
                *watchman_opening,
                None,
                alloc::format!("{watchman_detail:?}"),
            ),
        };
        *atelier_notice = AtelierNotice::WatchmanWakeNotice(watchman_tab, watchman_event);
    }
}

pub(super) fn foreman_fault_format(
    atelier_data: &ForemanRunnerNotice,
) -> Option<(String, Option<String>, DiaryExit)> {
    let ForemanRunnerNotice::ForemanStateNotice(atelier_state) = atelier_data else {
        return None;
    };
    let atelier_fault = atelier_state.foreman_state_fault.as_ref()?;
    let atelier_exit = atelier_fault.foreman_fault_exit.as_ref()?;
    let atelier_output = atelier_state.foreman_state_output.as_deref().unwrap_or("");
    let atelier_symbol = atelier_exit
        .foreman_exit_symbol
        .as_deref()
        .map(|atelier_name| alloc::format!(" {atelier_name}"))
        .unwrap_or_default();
    let atelier_summary = alloc::format!(
        "Encode failed '{atelier_output}' (exit {}{atelier_symbol})",
        atelier_exit.foreman_exit_code
    );
    let atelier_detail = match &atelier_fault.foreman_fault_cause {
        ForemanCause::ForemanExecutionCause(atelier_reason)
        | ForemanCause::ForemanSettlementCause(atelier_reason)
        | ForemanCause::ForemanCleanupCause(atelier_reason)
            if !atelier_reason.is_empty() =>
        {
            Some(atelier_reason.clone())
        }
        _ => None,
    };
    Some((
        atelier_summary,
        atelier_detail,
        DiaryExit {
            diary_exit_code: atelier_exit.foreman_exit_code,
            diary_exit_key: atelier_exit.foreman_exit_key.clone(),
            diary_exit_symbol: atelier_exit.foreman_exit_symbol.clone(),
            diary_exit_visibility: atelier_exit.foreman_exit_visibility,
        },
    ))
}

pub(super) fn watchman_fault_format(
    atelier_item: &WatchmanNotice,
) -> Option<(String, Option<String>, DiaryExit)> {
    let WatchmanNotice::WatchmanNoticeFailure(_, Some(atelier_exit), atelier_detail) = atelier_item
    else {
        return None;
    };
    let atelier_symbol = atelier_exit
        .watchman_exit_symbol
        .as_deref()
        .map(|atelier_name| alloc::format!(" {atelier_name}"))
        .unwrap_or_default();
    let atelier_summary = alloc::format!(
        "Detection sweep failed (exit {}{atelier_symbol})",
        atelier_exit.watchman_exit_code
    );
    Some((
        atelier_summary,
        (!atelier_detail.is_empty()).then(|| atelier_detail.clone()),
        DiaryExit {
            diary_exit_code: atelier_exit.watchman_exit_code,
            diary_exit_key: atelier_exit.watchman_exit_key.clone(),
            diary_exit_symbol: atelier_exit.watchman_exit_symbol.clone(),
            diary_exit_visibility: atelier_exit.watchman_exit_visibility,
        },
    ))
}

pub(super) fn watchman_event_build(atelier_item: WatchmanNotice) -> WatchmanWakeEvent {
    match atelier_item {
        WatchmanNotice::WatchmanFractionNotice(atelier_opening) => {
            WatchmanWakeEvent::WatchmanWakeFraction(atelier_opening)
        }
        WatchmanNotice::WatchmanNoticeCancellation(atelier_opening) => {
            WatchmanWakeEvent::WatchmanWakeCancellation(atelier_opening)
        }
        WatchmanNotice::WatchmanNoticeCeiling(atelier_opening) => {
            WatchmanWakeEvent::WatchmanWakeCeiling(atelier_opening)
        }
        WatchmanNotice::WatchmanNoticeFailure(atelier_opening, atelier_exit, atelier_detail) => {
            WatchmanWakeEvent::WatchmanWakeFailure(atelier_opening, atelier_exit, atelier_detail)
        }
        WatchmanNotice::WatchmanNoticeCompletion(atelier_key, atelier_data) => {
            WatchmanWakeEvent::WatchmanWakeCompletion(atelier_key, atelier_data)
        }
    }
}

pub(super) fn atelier_gate_create(atelier_notice_port: Arc<dyn AtelierNoticePort>) -> AtelierGate {
    AtelierGate {
        atelier_gate_closure: AtomicBool::new(false),
        atelier_gate_count: AtomicUsize::new(0),
        atelier_notice_port,
    }
}

pub(super) fn atelier_gate_claim(atelier_gate: &AtelierGate) -> bool {
    if atelier_gate.atelier_gate_closure.load(Ordering::Acquire) {
        return false;
    }
    atelier_gate
        .atelier_gate_count
        .fetch_add(1, Ordering::AcqRel);
    if atelier_gate.atelier_gate_closure.load(Ordering::Acquire) {
        atelier_gate
            .atelier_gate_count
            .fetch_sub(1, Ordering::AcqRel);
        return false;
    }
    true
}

pub(super) fn atelier_gate_release(atelier_gate: &AtelierGate) {
    atelier_gate
        .atelier_gate_count
        .fetch_sub(1, Ordering::AcqRel);
}

pub(super) fn atelier_gate_close(atelier_gate: &AtelierGate) -> bool {
    atelier_gate
        .atelier_gate_closure
        .store(true, Ordering::SeqCst);
    atelier_gate.atelier_gate_count.load(Ordering::SeqCst) == 0
}

pub(super) fn roundsman_wake_build(
    atelier_wake: &Option<AtelierWakeRelay>,
) -> Option<RoundsmanWake> {
    let atelier_relay = Arc::clone(atelier_wake.as_ref()?);
    Some(Arc::new(move |atelier_key, atelier_report| {
        atelier_relay(AtelierWake::RoundsmanWake(atelier_key, atelier_report));
    }))
}

pub(super) fn footage_wake_build(
    atelier_wake: &Option<AtelierWakeRelay>,
    atelier_tab: [u8; 16],
) -> Option<FootageWake> {
    let atelier_relay = Arc::clone(atelier_wake.as_ref()?);
    Some(Arc::new(move |atelier_key, atelier_report| {
        atelier_relay(AtelierWake::FootageWake(
            atelier_tab,
            atelier_key,
            atelier_report,
        ));
    }))
}

pub(super) fn chandler_wake_build(atelier_wake: &Option<AtelierWakeRelay>) -> Option<ChandlerWake> {
    let atelier_relay = Arc::clone(atelier_wake.as_ref()?);
    Some(Arc::new(
        move |chandler_mode, chandler_serial, chandler_report| {
            atelier_relay(AtelierWake::ChandlerWake(
                chandler_mode,
                chandler_serial,
                chandler_report,
            ));
        },
    ))
}

pub(super) fn atelier_startup_send(
    atelier_work: &mut AtelierSession,
    preference_status: &PreferenceStartupStatus,
    atelier_gate: Option<&AtelierGate>,
) -> bool {
    if atelier_work.atelier_startup_flag
        || matches!(
            preference_status,
            PreferenceStartupStatus::PreferenceStartupAbsence
                | PreferenceStartupStatus::PreferenceStartupDeferral
        )
    {
        return false;
    }
    atelier_work.atelier_startup_flag = true;
    atelier_gate_publish(atelier_gate, &[AtelierNotice::AtelierNoticeStartup]);
    true
}

pub(super) fn atelier_gate_publish(
    atelier_gate: Option<&AtelierGate>,
    atelier_notice_list: &[AtelierNotice],
) {
    if let Some(atelier_gate) = atelier_gate {
        for atelier_notice in atelier_notice_list {
            let _ = super::AtelierEntrance.atelier_gate_send(atelier_gate, atelier_notice.clone());
        }
    }
}
