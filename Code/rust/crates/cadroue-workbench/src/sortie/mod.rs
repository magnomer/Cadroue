mod chain;
pub mod contract;
mod conversion;
mod course;
mod intent;
mod plan;
mod record;
mod report;
mod session;
mod work;

use crate::cantle::{CantleEntrance, contract::CantleContract as _};
use crate::formulary::{FormularyEntrance, contract::*};
use crate::itinerary::{ItineraryEntrance, contract::*};
use crate::lading::contract::LadingSnapshot;
use crate::quire::{QuireEntrance, contract::*};
use crate::regimen::{
    RegimenEntrance,
    contract::{RegimenContract as _, RegimenSession},
};
use crate::salve::{SalveEntrance, contract::*};
use crate::sortie::contract::{SortieKind::*, SortieRefusal::*, *};
use crate::sortie::conversion::SortieStageOrder;
use crate::sortie::plan::SortiePriority;
use alloc::{string::String, sync::Arc, vec::Vec};
use cadroue_application::{
    cache::contract::CacheContract as Cache,
    covey::contract::{CoveyContract as Covey, CoveyItem},
    depot::contract::{DepotContract as Depot, DepotWorkEntry, DepotWorkOrder, DepotWorkResult},
    marshal::{
        MarshalEntrance,
        contract::{MarshalAnswer, MarshalWake},
    },
    supply::ApplicationSupply,
    timekeeper::contract::TimekeeperContract as Timekeeper,
    vault::contract::VaultContract as Vault,
    wayfinder::contract::WayfinderContract,
    wharf::contract::WharfContract as Wharf,
};

const SORTIE_DRAIN_TIMEOUT: u64 = 5_000;

pub struct SortieEntrance;

macro_rules! sortie_route_run {
    ($(fn $sortie_method:ident($($sortie_input:ident: $sortie_type:ty),* $(,)?)
        $(-> $sortie_output:ty)? => $sortie_body:expr;)+) => {$(
        fn $sortie_method(&self, $($sortie_input: $sortie_type),*) $(-> $sortie_output)?
        { $sortie_body }
    )+};
    (@free $(fn $sortie_method:ident($($sortie_input:ident: $sortie_type:ty),* $(,)?)
        -> $sortie_output:ty => $sortie_body:expr;)+) => {$(
        fn $sortie_method($($sortie_input: $sortie_type),*) -> $sortie_output { $sortie_body }
    )+};
}

impl SortieContract for SortieEntrance {
    sortie_route_run! {
        fn sortie_action_start(sortie: &SortieSession, formulary: &FormularySession,
            sortie_action: SortieAction<'_>, sortie_rack: SortieRack<'_>,
            sortie_gesture: SortieGesture, sortie_tracks: Option<Vec<SortieTrack>>,
            sortie_sources: &LadingSnapshot) -> Result<usize, SortieRefusal> => {
            let sortie_tab = sortie_action.sortie_tab;
            let sortie_kind = course::sortie_action_read(&sortie_action)?;
            if work::sortie_operation_check(sortie, sortie_tab) {
                return Err(SortieRefusalRestriction);
            }
            let sortie_source = sortie_rack.sortie_source.ok_or(SortieRefusalSource)?;
            let sortie_sections = sortie_rack.sortie_cantle
                .and_then(|sortie_history| CantleEntrance.cantle_draft_read(sortie_history).ok());
            let (sortie_crop, sortie_balance) = RegimenEntrance.regimen_work_resolve(
                sortie_rack.sortie_regimen, sortie_tab);
            let sortie_color = RegimenEntrance.regimen_color_resolve(
                sortie_rack.sortie_regimen, sortie_tab);
            let sortie_audio = ItineraryEntrance.itinerary_audio_read(
                sortie_rack.sortie_itinerary, sortie_tab);
            let sortie_fix = sortie_rack.sortie_salve.and_then(|sortie_salve|
                SalveEntrance.salve_intent_read(sortie_salve, sortie_tab));
            let sortie_supply = &sortie.sortie_supply;
            let (sortie_sel, sortie_src, sortie_tgt) =
                sortie_dispatch_prepare(sortie, formulary, (sortie_tab, None))?;
            let sortie_key = WayfinderContract::wayfinder_key_read(
                &sortie_supply.wayfinder_entrance, sortie_source);
            let sortie_keys: Vec<String> = sortie_sources.lading_snapshot_entries.iter()
                .map(|sortie_i| WayfinderContract::wayfinder_key_read(
                    &sortie_supply.wayfinder_entrance, &sortie_i.lading_entry_path)).collect();
            let sortie_batch = course::sortie_batch_find(
                &sortie_sources.lading_snapshot_entries, &sortie_keys, &sortie_key);
            let sortie_filtered = course::sortie_sections_filter(sortie_sections.as_ref()
                .map_or(&[], |sortie_draft| &sortie_draft.cantle_current.cantle_draft_pieces));
            let sortie_intent = intent::SortieIntent {
                sortie_intent_crop: intent::sortie_crop_convert(
                    (sortie_kind == SortieKindEdit).then_some(sortie_crop)),
                sortie_intent_color: intent::sortie_color_convert(sortie_balance, &sortie_color),
                sortie_intent_audio: intent::sortie_audio_convert(sortie_audio.as_ref()),
                sortie_intent_fix: intent::sortie_fix_convert(sortie_fix.as_ref()),
            };
            let sortie_entries = conversion::sortie_candidate_prepare(
                sortie_tab, sortie_kind, sortie_source, sortie_action.sortie_title,
                plan::sortie_gesture_resolve(sortie_gesture), &sortie_sel, sortie_batch,
                (sortie_tgt, sortie_src), sortie_tracks, &sortie_filtered, sortie_intent)?;
            report::sortie_admission_read(&sortie_item_commit(sortie_supply, sortie_tab, true,
                sortie_entries), true).map(|(sortie_count, _)| sortie_count)
        };
        fn sortie_totality_start(sortie_action: SortieAction<'_>, sortie_source: Option<String>,
            sortie_tracks: Option<Vec<SortieTrack>>, sortie_sources: LadingSnapshot,
            sortie: &mut SortieSession, formulary: &FormularySession,
            sortie_wake: Option<SortieWakePort>) -> Result<SortieStartState, SortieRefusal> => {
            let sortie_tab = sortie_action.sortie_tab;
            let sortie_kind = course::sortie_action_read(&sortie_action)?;
            if sortie_sources.lading_snapshot_entries.is_empty() {
                return Err(SortieRefusalSource);
            }
            let sortie_wake = sortie_wake.ok_or(SortieRefusalUnavailability)?;
            let sortie_sel = sortie_selection_read(Some(formulary), sortie_tab);
            let (sortie_ser, mut sortie_members, sortie_delivery, sortie_ref) =
                match session::sortie_start_open(sortie,
                    (sortie_kind, sortie_tab, String::from(sortie_action.sortie_title)),
                    sortie_sources, sortie_sel) {
                Ok(sortie_res) => sortie_res,
                Err(sortie_adm) => return Ok(sortie_adm),
            };
            if let (Some(sortie_source), Some(sortie_tracks)) = (sortie_source, sortie_tracks) {
                let sortie_key = WayfinderContract::wayfinder_key_read(
                    &sortie.sortie_supply.wayfinder_entrance, &sortie_source);
                for sortie_member in &mut sortie_members {
                    if sortie_key == WayfinderContract::wayfinder_key_read(
                        &sortie.sortie_supply.wayfinder_entrance,
                        &sortie_member.sortie_member_entry.lading_entry_path) {
                        sortie_member.sortie_member_tracks = Some(sortie_tracks.clone());
                    }
                }
            }
            let sortie_cb: MarshalWake<DepotWorkResult> = Arc::new(move |_, sortie_ans|
                sortie_wake(sortie_tab, sortie_ser, report::sortie_result_convert(sortie_ans)));
            let sortie_supply = Arc::clone(&sortie.sortie_supply);
            let sortie_res = MarshalEntrance::marshal_task_start(
                &sortie.sortie_supply.marshal_entrance, Default::default(),
                move |sortie_cancellation| {
                    let mut sortie_list = Vec::with_capacity(sortie_members.len());
                    for sortie_member in &sortie_members {
                        if sortie_cancellation.load(core::sync::atomic::Ordering::Acquire) {
                            return None;
                        }
                        let sortie_entry = &sortie_member.sortie_member_entry;
                        let sortie_intent = sortie_intent_load(&sortie_supply,
                            sortie_delivery.sortie_delivery_kind,
                            &sortie_entry.lading_entry_path, None);
                        sortie_list.push((sortie_member.sortie_member_ordinal, sortie_entry,
                            sortie_intent, sortie_member.sortie_member_tracks.clone()));
                    }
                    let sortie_order = report::sortie_order_convert(&sortie_delivery, &sortie_list);
                    Some(Depot::depot_work_run(&sortie_supply.depot_entrance,
                        sortie_order, &sortie_cancellation))
                }, Some(sortie_cb)).map_err(|_| SortieRefusalUnavailability);
            Ok(session::sortie_start_finish(sortie,
                (sortie_ser, sortie_tab, sortie_ref),
                sortie_res, sortie_moment_read(sortie)))
        };
        fn sortie_group_start(sortie_action: SortieAction<'_>,
            sortie_groups: Vec<SortieCohortGroup>, sortie: &mut SortieSession,
            formulary: &FormularySession, sortie_wake: Option<SortieWakePort>)
            -> Result<SortieStartState, SortieRefusal> => {
            let sortie_tab = sortie_action.sortie_tab;
            let sortie_kind = course::sortie_action_read(&sortie_action)?;
            if sortie_kind != SortieKindCombination { return Err(SortieRefusalIncompatibility); }
            if sortie_groups.is_empty() { return Err(SortieRefusalEmptiness); }
            let sortie_wake = sortie_wake.ok_or(SortieRefusalUnavailability)?;
            let sortie_sel = sortie_selection_read(Some(formulary), sortie_tab);
            let (sortie_ser, sortie_delivery, sortie_ref) = match session::sortie_delivery_open(
                sortie, (sortie_kind, sortie_tab, String::from(sortie_action.sortie_title)),
                sortie_sel) {
                Ok(sortie_res) => sortie_res,
                Err(sortie_adm) => return Ok(sortie_adm),
            };
            let sortie_cb: MarshalWake<DepotWorkResult> = Arc::new(move |_, sortie_ans|
                sortie_wake(sortie_tab, sortie_ser, report::sortie_result_convert(sortie_ans)));
            let sortie_supply = Arc::clone(&sortie.sortie_supply);
            let sortie_res = MarshalEntrance::marshal_task_start(
                &sortie.sortie_supply.marshal_entrance, Default::default(),
                move |sortie_cancellation| {
                    if sortie_cancellation.load(core::sync::atomic::Ordering::Acquire) {
                        return None;
                    }
                    let sortie_relay = sortie_delivery.sortie_delivery_relay.map(|sortie_target| {
                        (sortie_target, sortie_delivery.sortie_delivery_origin)
                    });
                    let depot_order_entries = conversion::sortie_combination_build(
                        sortie_delivery.sortie_delivery_origin,
                        &sortie_delivery.sortie_delivery_title,
                        sortie_delivery.sortie_delivery_priority,
                        sortie_delivery.sortie_delivery_selection.as_ref(),
                        sortie_relay, None, &sortie_groups);
                    Some(Depot::depot_work_run(&sortie_supply.depot_entrance, DepotWorkOrder {
                        depot_order_origin: sortie_delivery.sortie_delivery_origin,
                        depot_order_seal: true, depot_order_entirety: false, depot_order_entries },
                        &sortie_cancellation))
                }, Some(sortie_cb)).map_err(|_| SortieRefusalUnavailability);
            Ok(session::sortie_start_finish(sortie, (sortie_ser, sortie_tab, sortie_ref),
                sortie_res, sortie_moment_read(sortie)))
        };
        fn sortie_cohort_finish(sortie: &mut SortieSession, sortie_tab: [u8; 16],
            sortie_receipt: SortieWorkReceipt) -> usize =>
            work::sortie_cohort_finish(sortie, sortie_tab,
                sortie_receipt, sortie_moment_read(sortie));
        fn sortie_totality_finish(sortie: &mut SortieSession, sortie_tab: [u8; 16],
            sortie_serial: u64, sortie_receipt: SortieWorkReceipt) =>
            work::sortie_receipt_record(sortie, sortie_tab, sortie_serial, sortie_receipt,
                sortie_moment_read(sortie));
        fn sortie_receipt_read(sortie: &SortieSession, sortie_serial: u64, sortie_page: u64)
            -> Result<SortieReceiptState, SortieRefusal> =>
            work::sortie_receipt_select(sortie, sortie_serial, sortie_page,
                sortie_moment_read(sortie));
        fn sortie_notices_remove(sortie: &mut SortieSession) -> Vec<SortiePendingNotice> =>
            session::sortie_notices_remove(sortie);
        fn sortie_drain_remove(sortie: &mut SortieSession) -> SortieDrain => {
            let (sortie_drain, sortie_cancel) = work::sortie_drain_remove(sortie);
            if let Some(sortie_tok) = sortie_cancel { let _ =
                Depot::depot_work_cancel(&sortie.sortie_supply.depot_entrance, sortie_tok); }
            sortie_drain };
        fn sortie_drain_run(sortie_drain: SortieDrain) => {
            if let Some(sortie_sup) = sortie_drain.sortie_drain_supply { let _ =
                Depot::depot_drain_run(&sortie_sup.depot_entrance,
                    &sortie_drain.sortie_drain_tokens, SORTIE_DRAIN_TIMEOUT); } };
        fn sortie_create(sortie_supply: Arc<ApplicationSupply>) -> SortieSession =>
            session::sortie_create(sortie_supply);
        fn sortie_preview_read(sortie: &SortieSession, regimen: &RegimenSession,
            itinerary: &ItinerarySession, sortie_tab: [u8; 16]) -> (String, String) => {
            let (sortie_crop, sortie_balance) =
                RegimenEntrance.regimen_work_resolve(regimen, sortie_tab);
            Wharf::wharf_preview_read(&sortie.sortie_supply.wharf_entrance,
                intent::sortie_crop_convert(Some(sortie_crop)),
                intent::sortie_color_convert(sortie_balance,
                    &RegimenEntrance.regimen_color_resolve(regimen, sortie_tab)),
                intent::sortie_audio_convert(
                    ItineraryEntrance.itinerary_audio_read(itinerary, sortie_tab).as_ref()))
        };
        fn sortie_view_read(sortie: &SortieSession, sortie_tab: [u8; 16])
            -> Result<SortieView, SortieRefusal> => course::sortie_view_read(sortie, sortie_tab);
        fn sortie_face_read(sortie: &SortieSession, quire: &QuireSession, sortie_tab: [u8; 16])
            -> Result<SortieFace, SortieReason> => course::sortie_face_read(sortie, sortie_tab,
                QuireEntrance.quire_kind_read(quire, sortie_tab),
                &QuireEntrance.quire_titles_read(quire));
        fn sortie_target_select(sortie: &mut SortieSession, quire: &QuireSession,
            sortie_tab: [u8; 16], sortie_target: SortieTarget) -> Result<bool, SortieReason> =>
            course::sortie_target_apply(sortie, sortie_tab, sortie_target,
                QuireEntrance.quire_kind_read(quire, sortie_tab),
                course::sortie_destination_read(sortie_target)
                    .and_then(|sortie_key| QuireEntrance.quire_kind_read(quire, sortie_key)));
        fn sortie_automation_set(sortie: &mut SortieSession, quire: &QuireSession,
            sortie_tab: [u8; 16], sortie_automation: bool) -> Result<bool, SortieReason> =>
            course::sortie_automation_apply(sortie, sortie_tab, sortie_automation,
                QuireEntrance.quire_kind_read(quire, sortie_tab));
        fn sortie_tab_clear(sortie: &mut SortieSession, sortie_tab: [u8; 16]) =>
            course::sortie_board_remove(sortie, sortie_tab);
        fn sortie_cohort_start(sortie: &SortieSession, formulary: &FormularySession,
            sortie_order: &SortieCohortOrder<'_>) -> Result<SortieWorkReceipt, SortieRefusal> => {
            if work::sortie_operation_check(sortie, sortie_order.sortie_cohort_origin) {
                return Err(SortieRefusalRestriction);
            }
            let (sortie_sel, sortie_src, sortie_tgt) = sortie_dispatch_prepare(sortie, formulary,
                (sortie_order.sortie_cohort_origin, sortie_order.sortie_cohort_relay))?;
            sortie_cohort_add(&sortie.sortie_supply, sortie_order,
                plan::sortie_gesture_resolve(sortie_order.sortie_cohort_gesture),
                &sortie_sel, (sortie_tgt, sortie_src)) };
        fn sortie_route_read(sortie: &SortieSession) -> Vec<([u8; 16], SortieTarget, bool)> =>
            course::sortie_route_read(sortie);
        fn sortie_chain_load(sortie: &SortieSession, sortie_batch: [u8; 16])
            -> Result<Option<SortieChain>, String> => Cache::cache_chain_read(
                &sortie.sortie_supply.cache_entrance, sortie_batch)
            .map(|sortie_entry| sortie_entry.map(chain::sortie_chain_read))
            .map_err(chain::sortie_failure_format);
        fn sortie_chain_save(sortie: &SortieSession, sortie_chain: &SortieChain)
            -> Result<(), String> => Cache::cache_chain_save(&sortie.sortie_supply.cache_entrance,
                &chain::sortie_chain_convert(sortie_chain)).map_err(chain::sortie_failure_format);
        fn sortie_chain_delete(sortie: &SortieSession, sortie_batch: [u8; 16])
            -> Result<(), String> => Cache::cache_chain_delete(&sortie.sortie_supply.cache_entrance,
                sortie_batch).map_err(chain::sortie_failure_format);
        fn sortie_stage_run(sortie: &SortieSession,
            sortie_delivery: (&SortieChainStage, [u8; 16], &[String]),
            formulary: Option<(&FormularySession, [u8; 16])>,
            sortie_retention: &ItineraryAudioRetention) -> SortieStageResult => {
            let mut sortie_item = sortie_delivery.0.clone();
            if sortie_item.sortie_stage_selection.is_none()
                && let Some((sortie_cat, sortie_tab)) = formulary
            { sortie_item.sortie_stage_selection =
                sortie_selection_read(Some(sortie_cat), sortie_tab).ok(); }
            sortie_stage_add(&sortie.sortie_supply, &SortieStageOrder {
                sortie_stage_item: &sortie_item, sortie_stage_batch: sortie_delivery.1,
                sortie_stage_paths: sortie_delivery.2, sortie_stage_retention: sortie_retention })
        };
    }
}

sortie_route_run! {
    @free
    fn sortie_moment_read(sortie: &SortieSession) -> u64 =>
        Timekeeper::timekeeper_monotonic_read(&sortie.sortie_supply.timekeeper_entrance);
    fn sortie_dispatch_prepare(sortie: &SortieSession, formulary: &FormularySession,
        sortie_anchor: ([u8; 16], Option<(SortieTarget, [u8; 16])>))
        -> Result<(FormularyEntry, [u8; 16], SortieTarget), SortieRefusal> => {
        let sortie_sel = sortie_selection_read(Some(formulary), sortie_anchor.0)?;
        let (sortie_src, sortie_tgt) =
            plan::sortie_target_read(sortie, sortie_anchor.0, sortie_anchor.1);
        Ok((sortie_sel, sortie_src, sortie_tgt))
    };
    fn sortie_selection_read(formulary: Option<&FormularySession>, sortie_tab: [u8; 16])
        -> Result<FormularyEntry, SortieRefusal> => FormularyEntrance
        .formulary_selection_read(formulary.ok_or(SortieRefusalVacancy)?, sortie_tab)
        .map_err(|_| SortieRefusalVacancy);
    fn sortie_intent_load(sortie_supply: &ApplicationSupply, sortie_kind: SortieKind,
        sortie_path: &str, sortie_ret: Option<&ItineraryAudioRetention>)
        -> intent::SortieIntent => match sortie_kind {
        SortieKindEdit => record::sortie_edit_convert(
            Vault::vault_edit_read(&sortie_supply.vault_entrance, sortie_path).ok().flatten()),
        SortieKindAudio => record::sortie_record_convert(
            Vault::vault_audio_read(&sortie_supply.vault_entrance, sortie_path).ok().flatten(),
            sortie_ret),
        SortieKindFix => record::sortie_plan_convert(
            Cache::cache_stamp_read(&sortie_supply.cache_entrance, sortie_path, 0).ok().and_then(
                |sortie_st| Cache::cache_plan_read(&sortie_supply.cache_entrance, &sortie_st)
                    .ok().flatten())),
        _ => intent::SortieIntent::default(),
    };
    fn sortie_item_commit(sortie_supply: &ApplicationSupply, sortie_tab: [u8; 16],
        sortie_entirety: bool, sortie_entries: Vec<DepotWorkEntry>) -> DepotWorkResult =>
        Depot::depot_work_run(&sortie_supply.depot_entrance, DepotWorkOrder {
            depot_order_origin: sortie_tab, depot_order_seal: true,
            depot_order_entirety: sortie_entirety, depot_order_entries: sortie_entries },
            &Default::default());
    fn sortie_cohort_add(sortie_supply: &ApplicationSupply, sortie_order: &SortieCohortOrder<'_>,
        sortie_priority: SortiePriority, sortie_sel: &FormularyEntry,
        sortie_relay: (SortieTarget, [u8; 16])) -> Result<SortieWorkReceipt, SortieRefusal> => {
        let sortie_entries = conversion::sortie_combination_build(
            sortie_order.sortie_cohort_origin, sortie_order.sortie_cohort_title,
            sortie_priority, Some(sortie_sel), Some(sortie_relay), None,
            sortie_order.sortie_cohort_groups);
        let sortie_result = sortie_item_commit(sortie_supply,
            sortie_order.sortie_cohort_origin, false, sortie_entries);
        let mut sortie_receipt = report::sortie_result_convert(
            MarshalAnswer::MarshalAnswerValue(sortie_result));
        sortie_receipt.sortie_receipt_summary.sortie_summary_gesture =
            sortie_order.sortie_cohort_gesture;
        Ok(sortie_receipt)
    };
    fn sortie_stage_add(sortie_supply: &ApplicationSupply, sortie_order: &SortieStageOrder<'_>)
        -> SortieStageResult => {
        let (sortie_kind, sortie_sel) = match report::sortie_stage_prepare(sortie_order)
            { Ok(sortie_pair) => sortie_pair, Err(sortie_res) => return sortie_res };
        let sortie_stage = sortie_order.sortie_stage_item;
        let sortie_paths = sortie_order.sortie_stage_paths.to_vec();
        let sortie_groups = (sortie_kind == SortieKindCombination
            && sortie_stage.sortie_stage_grouping).then(|| {
            let sortie_items: Vec<CoveyItem> = sortie_paths.iter().map(|sortie_p| CoveyItem {
                covey_item_stem: WayfinderContract::wayfinder_stem_read(
                    &sortie_supply.wayfinder_entrance, sortie_p),
                covey_item_path: sortie_p.clone(),
            }).collect();
            Covey::covey_groups_resolve(&sortie_supply.covey_entrance, &sortie_items,
                report::sortie_mode_convert(sortie_stage.sortie_stage_strictness),
                report::sortie_group_convert(sortie_stage.sortie_stage_naming))
        });
        let sortie_entries = if sortie_kind == SortieKindCombination {
            let sortie_cohort_groups: Vec<SortieCohortGroup> =
                report::sortie_batches_build(sortie_kind, sortie_paths, sortie_groups)
                    .into_iter().map(|(sortie_list, sortie_grp)| SortieCohortGroup {
                        sortie_group_name: sortie_grp.unwrap_or_default(),
                        sortie_group_batch: sortie_order.sortie_stage_batch,
                        sortie_group_members: sortie_list.into_iter().map(|sortie_member_path|
                            SortieCohortMember {
                                sortie_member_path,
                                sortie_member_batch: sortie_order.sortie_stage_batch,
                                sortie_member_seal: false,
                            }).collect(),
                    }).collect();
            conversion::sortie_combination_build(sortie_stage.sortie_stage_tab,
                &sortie_stage.sortie_stage_title, SortiePriority::SortieStandardPriority,
                Some(sortie_sel), plan::sortie_relay_read(sortie_stage),
                Some(sortie_stage.sortie_stage_key), &sortie_cohort_groups)
        } else {
            let mut sortie_entries = Vec::new();
            for (sortie_ordinal, (sortie_list, sortie_grp)) in
                report::sortie_batches_build(sortie_kind, sortie_paths, sortie_groups)
                    .into_iter().enumerate() {
                for sortie_src in sortie_list {
                    let sortie_int = sortie_intent_load(sortie_supply, sortie_kind, &sortie_src,
                        Some(sortie_order.sortie_stage_retention));
                    sortie_entries.push(conversion::sortie_proposal_build(sortie_ordinal,
                        None, &conversion::sortie_stage_build(
                            sortie_order, sortie_kind, sortie_sel, (sortie_src, sortie_grp.clone()),
                            sortie_int)));
                }
            }
            sortie_entries
        };
        report::sortie_stage_finish(&sortie_item_commit(sortie_supply,
            sortie_stage.sortie_stage_tab, false, sortie_entries))
    };
}
