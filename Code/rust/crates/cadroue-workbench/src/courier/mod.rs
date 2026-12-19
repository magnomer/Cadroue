pub mod contract;
mod format;
mod seal;
mod stage;

use self::{format::*, seal::*, stage::*};
use crate::{
    convoy::{ConvoyEntrance as ConvoyWork, contract::ConvoyContract as _},
    courier::contract::*,
    imprimatur::{
        ImprimaturEntrance as Imprimatur,
        contract::{ImprimaturCohort, ImprimaturContract as _},
    },
    itinerary::{ItineraryEntrance as Itinerary, contract::*},
    lading::{LadingEntrance as LadingWork, contract::*},
    quire::{QuireEntrance as Quire, contract::QuireContract as _},
    sluice::{SluiceEntrance as SluiceWork, contract::*},
    sortie::{SortieEntrance as Sortie, contract::*},
    weir::{WeirEntrance as Weir, contract::WeirContract as _},
};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};
use cadroue_application::wayfinder::contract::WayfinderContract;

pub struct CourierEntrance;

impl CourierContract for CourierEntrance {
    fn courier_arrival_run(
        &self,
        courier_rack: &mut CourierRack<'_>,
        courier_arrival: &CourierRelayArrival,
        courier_relay: &CourierRelayComposition<'_>,
    ) -> CourierRelaySummary {
        let mut courier_summary = CourierRelaySummary::default();
        let quire_tab = courier_arrival.courier_arrival_tab;
        let sortie_batch = courier_arrival.courier_arrival_batch;
        let lading_path = &courier_arrival.courier_arrival_path;
        Imprimatur.imprimatur_pending_remove(courier_rack.courier_imprimatur, sortie_batch);
        let sortie_kind = Quire
            .quire_kind_read(courier_rack.courier_quire, quire_tab)
            .and_then(courier_kind_convert);
        let sortie_view = Sortie
            .sortie_view_read(courier_rack.courier_sortie, quire_tab)
            .ok()
            .filter(|sortie_view| sortie_view.sortie_view_automation);
        match (sortie_kind, sortie_view) {
            (Some(SortieChainKind::SortieChainChannel), Some(_)) => {
                let mut sluice_rack = SluiceRack {
                    sluice_quire: courier_rack.courier_quire,
                    sluice_lading: courier_rack.courier_lading,
                    sluice_weir: courier_rack.courier_weir,
                    sluice_sortie: courier_rack.courier_sortie,
                    sluice_imprimatur: courier_rack.courier_imprimatur,
                    wayfinder_entrance: courier_relay.courier_relay_path,
                };
                let sluice_summary = SluiceWork.sluice_arrival_run(
                    &mut sluice_rack,
                    &courier_arrival_build(courier_arrival),
                    &SluiceIntake {
                        sluice_intake_emptying: courier_relay.courier_relay_emptying,
                    },
                );
                courier_channel_add(&mut courier_summary, sluice_summary);
            }
            (Some(SortieChainKind::SortieChainCombination), Some(_)) => {}
            (Some(sortie_kind), Some(sortie_view)) => {
                let formulary_session = courier_rack
                    .courier_formulary
                    .map(|formulary_store| (formulary_store, quire_tab));
                let sortie_stage = courier_stage_build(
                    quire_tab,
                    sortie_kind,
                    &Quire.quire_titles_read(courier_rack.courier_quire),
                    sortie_view.sortie_view_target,
                );
                let sortie_result = Sortie.sortie_stage_run(
                    courier_rack.courier_sortie,
                    (
                        &sortie_stage,
                        sortie_batch,
                        core::slice::from_ref(lading_path),
                    ),
                    formulary_session,
                    &Itinerary.itinerary_retention_read(courier_rack.courier_itinerary, quire_tab),
                );
                courier_result_add(&mut courier_summary, sortie_result, None);
            }
            _ => courier_trace_add(
                &mut courier_summary,
                CourierTraceEvent::CourierTraceOmission {
                    courier_event_name: String::from(
                        courier_relay
                            .courier_relay_path
                            .wayfinder_leaf_read(lading_path),
                    ),
                },
            ),
        }
        courier_summary
    }

    fn courier_stage_run(
        &self,
        courier_rack: &mut CourierRack<'_>,
        courier_item: &SortieRelayItem,
        (courier_items, courier_relay): (&[SortieRelayItem], &CourierRelayComposition<'_>),
        courier_chains: &mut BTreeMap<[u8; 16], Option<SortieChain>>,
        courier_table: &mut BTreeSet<[u8; 16]>,
        courier_summary: &mut CourierRelaySummary,
    ) -> bool {
        courier_stage_apply(
            courier_rack,
            courier_item.sortie_relay_target,
            &mut CourierContext {
                courier_item,
                courier_items,
                courier_relay,
                courier_chains,
                courier_table,
                courier_summary,
            },
        )
    }

    fn courier_deferred_run(
        &self,
        courier_context: (&ItinerarySession, &LadingRack, &SortieSession),
        courier_source: (&[SortieRelayItem], &CourierRelayComposition<'_>),
        courier_chains: &mut BTreeMap<[u8; 16], Option<SortieChain>>,
        courier_summary: &mut CourierRelaySummary,
    ) {
        for sortie_chain in courier_chains.values_mut().flatten() {
            for sortie_key in courier_stage_read(sortie_chain) {
                courier_batch_run(
                    courier_context,
                    sortie_chain,
                    sortie_key,
                    courier_source,
                    courier_summary,
                );
            }
        }
    }

    fn courier_seal_run(
        &self,
        courier_rack: &mut CourierRack<'_>,
        (courier_items, courier_relay): (&[SortieRelayItem], &CourierRelayComposition<'_>),
        courier_chains: &BTreeMap<[u8; 16], Option<SortieChain>>,
        courier_summary: &mut CourierRelaySummary,
    ) {
        let mut courier_plan = ConvoyWork.convoy_tabs_sync(
            courier_rack.courier_quire,
            courier_rack.courier_lading,
            courier_rack.courier_covey,
            courier_rack.courier_sortie,
        );
        courier_tabs_append(courier_summary, courier_plan.convoy_plan_tabs);
        if courier_plan.convoy_plan_map.is_empty() {
            return;
        }
        let courier_edges = courier_route_build(
            &Sortie.sortie_route_read(courier_rack.courier_sortie),
            &Weir.weir_route_read(courier_rack.courier_weir),
        );
        let lading_state = &courier_rack.courier_lading.lading_relay_state;
        let (imprimatur_items, mut imprimatur_receipts) = courier_cohort_prepare(
            courier_items,
            courier_relay,
            courier_chains,
            &lading_state.lading_relay_receipt,
        );
        imprimatur_receipts.extend(&lading_state.lading_relay_omission);
        let courier_cohorts: Vec<_> = courier_plan
            .convoy_plan_map
            .iter()
            .map(
                |(&(sortie_batch, quire_tab), convoy_result)| ImprimaturCohort {
                    imprimatur_cohort_batch: sortie_batch,
                    imprimatur_cohort_tab: quire_tab,
                    imprimatur_cohort_producer: !convoy_result.as_ref().is_ok_and(
                        |convoy_evaluation| convoy_evaluation.covey_evaluation_group.is_empty(),
                    ),
                },
            )
            .collect();
        let imprimatur_reading = Imprimatur.imprimatur_cohort_read(
            courier_rack.courier_imprimatur,
            &courier_edges,
            &imprimatur_items,
            &courier_cohorts,
            &imprimatur_receipts,
        );
        for imprimatur_cohort in imprimatur_reading.imprimatur_reading_cohort {
            let quire_tab = imprimatur_cohort.imprimatur_cohort_tab;
            let sortie_batch = imprimatur_cohort.imprimatur_cohort_batch;
            let courier_key = (sortie_batch, quire_tab);
            let Some(convoy_evaluation) = courier_plan.convoy_plan_map.remove(&courier_key) else {
                continue;
            };
            let convoy_result = ConvoyWork.convoy_cohort_run(
                &courier_combination_build(courier_rack),
                courier_key,
                convoy_evaluation,
            );
            if convoy_result.convoy_run_count == 0
                && !Imprimatur.imprimatur_notice_record(
                    courier_rack.courier_imprimatur,
                    courier_key,
                    alloc::format!("{:?}", convoy_result.convoy_run_trace),
                )
            {
                continue;
            }
            if courier_merger_add(courier_summary, convoy_result) > 0 {
                Imprimatur.imprimatur_fire_record(
                    courier_rack.courier_imprimatur,
                    sortie_batch,
                    quire_tab,
                );
                courier_tabs_append(courier_summary, alloc::vec![quire_tab]);
            }
        }
    }
}

fn courier_chain_save(
    sortie_session: &SortieSession,
    courier_context: &mut CourierContext<'_>,
) -> bool {
    let sortie_batch = courier_context.courier_item.sortie_relay_batch;
    let Some(Some(sortie_chain)) = courier_context.courier_chains.get(&sortie_batch) else {
        return false;
    };
    let Err(courier_event_detail) = Sortie.sortie_chain_save(sortie_session, sortie_chain) else {
        return true;
    };
    courier_trace_add(
        courier_context.courier_summary,
        CourierTraceEvent::CourierTraceStorage {
            courier_event_detail,
        },
    );
    false
}

fn courier_stage_apply(
    courier_rack: &mut CourierRack<'_>,
    sortie_target: [u8; 16],
    courier_context: &mut CourierContext<'_>,
) -> bool {
    let Some(sortie_stage) = courier_stage_find(courier_context, sortie_target) else {
        return false;
    };
    let sortie_item = courier_context.courier_item;
    let sortie_batch = sortie_item.sortie_relay_batch;
    let lading_path = &sortie_item.sortie_relay_output;
    if courier_cycle_record(
        &mut courier_rack.courier_lading.lading_relay_state,
        sortie_target,
        sortie_stage.sortie_stage_tab,
        courier_context,
    ) {
        let _ = courier_chain_save(courier_rack.courier_sortie, courier_context);
        return true;
    }
    let courier_name = courier_context
        .courier_relay
        .courier_relay_path
        .wayfinder_leaf_read(lading_path);
    let mut lading_seal = sortie_stage.sortie_stage_automation;
    if sortie_stage.sortie_stage_kind == SortieChainKind::SortieChainChannel && lading_seal {
        let (sortie_keys, weir_rules) = courier_channel_prepare(courier_context, &sortie_stage);
        let weir_answer = Weir.weir_stage_resolve(
            courier_rack.courier_weir,
            &weir_rules,
            &sortie_keys,
            courier_name,
        );
        let sortie_key = sortie_stage.sortie_stage_key;
        if let Some(weir_target) = courier_channel_apply(courier_context, sortie_key, &weir_answer)
        {
            let courier_flag = courier_stage_apply(courier_rack, weir_target, courier_context);
            courier_channel_clear(courier_context, sortie_key);
            if courier_flag {
                let _ = courier_chain_save(courier_rack.courier_sortie, courier_context);
            }
            return courier_flag;
        }
        lading_seal = false;
    }
    let lading_delivery = LadingWork::lading_delivery_apply(
        &LadingWork,
        courier_rack.courier_lading,
        sortie_stage.sortie_stage_tab,
        lading_path,
        sortie_batch,
    );
    let lading_state = &mut courier_rack.courier_lading.lading_relay_state;
    if !courier_delivery_accept(
        lading_state,
        &sortie_stage,
        courier_name,
        lading_seal,
        lading_delivery,
        courier_context,
    ) || !courier_chain_save(courier_rack.courier_sortie, courier_context)
    {
        return false;
    }
    lading_state
        .lading_relay_receipt
        .insert(sortie_item.sortie_relay_work);
    if courier_stage_check(&sortie_stage, courier_name, courier_context)
        && let Some(Some(sortie_chain)) = courier_context.courier_chains.get_mut(&sortie_batch)
    {
        courier_batch_run(
            (
                courier_rack.courier_itinerary,
                courier_rack.courier_lading,
                courier_rack.courier_sortie,
            ),
            sortie_chain,
            sortie_stage.sortie_stage_key,
            (courier_context.courier_items, courier_context.courier_relay),
            courier_context.courier_summary,
        );
    }
    true
}

fn courier_batch_run(
    courier_context: (&ItinerarySession, &LadingRack, &SortieSession),
    sortie_chain: &mut SortieChain,
    sortie_key: [u8; 16],
    (courier_items, courier_relay): (&[SortieRelayItem], &CourierRelayComposition<'_>),
    courier_summary: &mut CourierRelaySummary,
) {
    let (itinerary_session, lading_rack, sortie_session) = courier_context;
    let Some((sortie_stage, sortie_inputs)) = courier_stage_prepare(sortie_chain, sortie_key)
    else {
        return;
    };
    let sortie_batch = sortie_chain.sortie_chain_batch;
    if sortie_stage.sortie_stage_kind == SortieChainKind::SortieChainCombination {
        let (imprimatur_edges, imprimatur_items) =
            courier_barrier_read(sortie_chain, courier_items, courier_relay);
        if !Imprimatur.imprimatur_stage_check(
            &imprimatur_edges,
            &imprimatur_items,
            &sortie_chain.sortie_chain_receipt,
            &sortie_inputs,
            sortie_batch,
            sortie_key,
        ) {
            return;
        }
    }
    let wayfinder_entrance = courier_relay.courier_relay_path;
    let lading_checks: Vec<_> = sortie_inputs
        .into_iter()
        .map(|lading_path| {
            let lading_flag = LadingWork::lading_path_check(&LadingWork, lading_rack, &lading_path);
            let lading_name = String::from(wayfinder_entrance.wayfinder_leaf_read(&lading_path));
            (lading_path, lading_name, lading_flag)
        })
        .collect();
    let (lading_list, mut lading_removal) = courier_input_sort(
        courier_items,
        sortie_batch,
        &sortie_stage,
        lading_checks,
        courier_summary,
    );
    if !lading_list.is_empty() {
        let sortie_retention =
            if sortie_stage.sortie_stage_kind == SortieChainKind::SortieChainCombination {
                ItineraryAudioRetention::default()
            } else {
                Itinerary.itinerary_retention_read(itinerary_session, sortie_stage.sortie_stage_tab)
            };
        let sortie_result = Sortie.sortie_stage_run(
            sortie_session,
            (&sortie_stage, sortie_batch, &lading_list),
            None,
            &sortie_retention,
        );
        courier_result_add(courier_summary, sortie_result, Some(&mut lading_removal));
    }
    if !lading_removal.is_empty() {
        courier_input_clear(sortie_chain, sortie_key, &lading_removal);
        let _ = Sortie.sortie_chain_save(sortie_session, sortie_chain);
    }
}
