pub mod contract;
mod disposition;
mod relay;

use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

use cadroue_application::{
    depot::contract::{DepotContract as Depot, DepotFailure},
    purser::contract::PurserContract as PurserUnit,
    wayfinder::contract::WayfinderContract,
};

use crate::convoy::{ConvoyEntrance as ConvoyWork, contract::ConvoyContract as _};
use crate::courier::{CourierEntrance as CourierWork, contract::*};
use crate::foreman::{ForemanEntrance as ForemanWork, contract::ForemanContract as _};
use crate::imprimatur::{ImprimaturEntrance as ImprimaturWork, contract::ImprimaturContract};
use crate::lading::{LadingEntrance as LadingWork, contract::LadingContract};
use crate::purser::contract::*;
use crate::quire::{
    QuireEntrance as Quire,
    contract::{QuireContract, QuireKind},
};
use crate::sortie::{
    SortieEntrance as SortieWork,
    contract::{SortieChain, SortieContract, SortieRelayItem, SortieSession},
};

pub struct PurserEntrance;

impl PurserContract for PurserEntrance {
    fn purser_relay_run(
        &self,
        purser_rack: &mut PurserRack<'_>,
        purser_relay: &CourierRelayComposition<'_>,
    ) -> Result<CourierRelaySummary, DepotFailure> {
        let purser_items = purser_items_load(purser_rack)?;
        let lading_state = &mut purser_rack.purser_lading.lading_relay_state;
        if lading_state.lading_relay_activity {
            lading_state.lading_relay_backlog = true;
            return Ok(CourierRelaySummary::default());
        }
        lading_state.lading_relay_activity = true;
        let mut purser_summary = CourierRelaySummary::default();
        loop {
            purser_rack
                .purser_lading
                .lading_relay_state
                .lading_relay_backlog = false;
            purser_pass_run(
                purser_rack,
                &purser_items,
                purser_relay,
                &mut purser_summary,
            );
            if !purser_rack
                .purser_lading
                .lading_relay_state
                .lading_relay_backlog
            {
                break;
            }
        }
        purser_rack
            .purser_lading
            .lading_relay_state
            .lading_relay_activity = false;
        if !purser_summary.courier_summary_arrival.is_empty() {
            self.purser_seal_run(purser_rack, purser_relay, &mut purser_summary)?;
        } else if purser_summary.courier_summary_addition > 0 {
            ForemanWork.foreman_summary_update(purser_rack.purser_foreman);
        }
        Ok(purser_summary)
    }

    fn purser_seal_run(
        &self,
        purser_rack: &mut PurserRack<'_>,
        purser_relay: &CourierRelayComposition<'_>,
        purser_summary: &mut CourierRelaySummary,
    ) -> Result<(), DepotFailure> {
        let mut purser_position = 0;
        while let Some(purser_arrival) = purser_summary.courier_summary_arrival.get(purser_position)
        {
            let purser_result = CourierWork.courier_arrival_run(
                &mut relay::purser_rack_build(purser_rack),
                purser_arrival,
                purser_relay,
            );
            purser_summary.courier_summary_count += purser_result.courier_summary_count;
            purser_summary.courier_summary_addition += purser_result.courier_summary_addition;
            purser_summary
                .courier_summary_trace
                .extend(purser_result.courier_summary_trace);
            purser_summary
                .courier_summary_tabs
                .extend(purser_result.courier_summary_tabs);
            purser_summary
                .courier_summary_arrival
                .extend(purser_result.courier_summary_arrival);
            purser_position += 1;
        }
        let purser_items = purser_items_load(purser_rack)?;
        let purser_batches = relay::purser_batches_read(&purser_items);
        let (purser_chains, purser_faults) = purser_chains_load(
            &purser_batches,
            purser_rack.purser_sortie,
            &mut purser_summary.courier_summary_trace,
        );
        let purser_list = relay::purser_items_filter(&purser_items, &purser_faults);
        let mut courier_rack = relay::purser_rack_build(purser_rack);
        CourierWork.courier_seal_run(
            &mut courier_rack,
            (&purser_list, purser_relay),
            &purser_chains,
            purser_summary,
        );
        if purser_summary.courier_summary_addition > 0 {
            ForemanWork.foreman_summary_update(purser_rack.purser_foreman);
        }
        Ok(())
    }
}

fn purser_items_load(purser_rack: &PurserRack<'_>) -> Result<Vec<SortieRelayItem>, DepotFailure> {
    let purser_supply = purser_rack.purser_supply;
    let purser_running = ForemanWork
        .foreman_snapshot_read(purser_rack.purser_foreman)
        .into_iter()
        .map(|foreman_entry| foreman_entry.foreman_snapshot_work)
        .collect();
    let purser_snapshot = Depot::depot_snapshot_read(&purser_supply.depot_entrance)?;
    let purser_entries = disposition::purser_entries_build(&purser_snapshot);
    let purser_status =
        PurserUnit::purser_relay_check(&purser_supply.purser_entrance, &purser_entries);
    Ok(disposition::purser_items_build(
        purser_entries,
        purser_status,
        &purser_snapshot,
        &purser_running,
    ))
}

fn purser_chains_load(
    purser_batches: &BTreeSet<[u8; 16]>,
    sortie_session: &SortieSession,
    purser_traces: &mut Vec<CourierRelayTrace>,
) -> (BTreeMap<[u8; 16], Option<SortieChain>>, BTreeSet<[u8; 16]>) {
    let mut purser_chains = BTreeMap::new();
    let mut purser_faults = BTreeSet::new();
    for &purser_batch in purser_batches {
        match SortieContract::sortie_chain_load(&SortieWork, sortie_session, purser_batch) {
            Ok(purser_chain) => {
                purser_chains.insert(purser_batch, purser_chain);
            }
            Err(purser_reason) => {
                relay::purser_caution_add(
                    purser_traces,
                    CourierTraceEvent::CourierTraceReading {
                        courier_event_detail: purser_reason,
                    },
                );
                purser_faults.insert(purser_batch);
            }
        }
    }
    (purser_chains, purser_faults)
}

fn purser_pass_run(
    purser_rack: &mut PurserRack<'_>,
    purser_items: &[SortieRelayItem],
    purser_relay: &CourierRelayComposition<'_>,
    purser_summary: &mut CourierRelaySummary,
) {
    let quire_titles = QuireContract::quire_titles_read(&Quire, purser_rack.purser_quire);
    let purser_titles = relay::purser_titles_build(&quire_titles);
    let (mut purser_batches, purser_departure) = relay::purser_state_clear(
        &mut purser_rack.purser_lading.lading_relay_state,
        purser_items,
    );
    let purser_trace = &mut purser_summary.courier_summary_trace;
    for &purser_batch in &purser_departure {
        if let Err(purser_reason) = SortieContract::sortie_chain_delete(
            &SortieWork,
            purser_rack.purser_sortie,
            purser_batch,
        ) {
            relay::purser_caution_add(
                purser_trace,
                CourierTraceEvent::CourierTraceDeletion {
                    courier_event_detail: purser_reason,
                },
            );
        }
    }
    let (mut purser_chains, purser_faults) =
        purser_chains_load(&purser_batches, purser_rack.purser_sortie, purser_trace);
    for sortie_chain in purser_chains.values().flatten() {
        purser_rack
            .purser_lading
            .lading_relay_state
            .lading_relay_receipt
            .extend(sortie_chain.sortie_chain_receipt.iter().copied());
    }
    let purser_keys =
        purser_keys_build(purser_items, &purser_rack.purser_supply.wayfinder_entrance);
    let purser_origin_map =
        LadingContract::lading_origin_read(&LadingWork, purser_rack.purser_lading);
    disposition::purser_provenance_read(
        purser_items,
        &mut purser_rack.purser_lading.lading_relay_state,
        &purser_keys,
        &purser_origin_map,
        &purser_chains,
    );
    let mut purser_pass = relay::PurserPassState::default();
    for purser_item in purser_items {
        let purser_label = relay::purser_label_read(purser_item);
        let purser_name = WayfinderContract::wayfinder_leaf_read(
            &purser_rack.purser_supply.wayfinder_entrance,
            purser_label,
        );
        match relay::purser_item_sort(
            &mut purser_rack.purser_lading.lading_relay_state,
            &mut purser_chains,
            &purser_faults,
            &purser_keys,
            purser_relay,
            (purser_item, purser_name),
            &mut purser_pass,
            &mut purser_summary.courier_summary_trace,
        ) {
            Some((false, purser_batch)) => {
                if let Some(Some(sortie_chain)) = purser_chains.get(&purser_batch) {
                    let _ = SortieContract::sortie_chain_save(
                        &SortieWork,
                        purser_rack.purser_sortie,
                        sortie_chain,
                    );
                }
            }
            Some((true, _)) => {
                let mut purser_table = BTreeSet::new();
                let mut courier_rack = relay::purser_rack_build(purser_rack);
                CourierWork.courier_stage_run(
                    &mut courier_rack,
                    purser_item,
                    (purser_items, purser_relay),
                    &mut purser_chains,
                    &mut purser_table,
                    purser_summary,
                );
            }
            None => {}
        }
    }
    let purser_targets: Vec<[u8; 16]> = purser_pass
        .purser_outputs
        .iter()
        .map(|(_, _, purser_target, _)| *purser_target)
        .collect();
    let lading_plan =
        relay::purser_delivery_build(purser_titles.clone(), purser_pass.purser_outputs);
    let lading_delivery =
        LadingContract::lading_relay_run(&LadingWork, purser_rack.purser_lading, &lading_plan);
    if lading_delivery.lading_summary_count > 0 {
        relay::purser_tabs_append(purser_summary, purser_targets);
    }
    relay::purser_summary_add(purser_summary, lading_delivery);
    for purser_item in purser_pass.purser_list {
        let lading_state = &mut purser_rack.purser_lading.lading_relay_state;
        if !lading_state
            .lading_relay_receipt
            .contains(&purser_item.sortie_relay_work)
        {
            continue;
        }
        let purser_target = purser_item.sortie_relay_target;
        if SortieContract::sortie_view_read(&SortieWork, purser_rack.purser_sortie, purser_target)
            .is_ok_and(|sortie_view| sortie_view.sortie_view_automation)
            && QuireContract::quire_kind_read(&Quire, purser_rack.purser_quire, purser_target)
                != Some(QuireKind::QuireKindMerger)
        {
            ImprimaturContract::imprimatur_pending_add(
                &ImprimaturWork,
                purser_rack.purser_imprimatur,
                purser_item.sortie_relay_batch,
            );
            purser_summary
                .courier_summary_arrival
                .push(relay::purser_arrival_build(purser_item));
        }
    }
    let purser_list = relay::purser_items_filter(purser_items, &purser_faults);
    CourierWork.courier_deferred_run(
        (
            purser_rack.purser_itinerary,
            purser_rack.purser_lading,
            purser_rack.purser_sortie,
        ),
        (&purser_list, purser_relay),
        &mut purser_chains,
        purser_summary,
    );
    let purser_origin_map = if purser_summary.courier_summary_count > 0 {
        LadingContract::lading_origin_read(&LadingWork, purser_rack.purser_lading)
    } else {
        purser_origin_map
    };
    let purser_releases = disposition::purser_disposition_read(
        purser_items,
        &mut purser_rack.purser_lading.lading_relay_state,
        &purser_keys,
        &purser_chains,
        &purser_faults,
        &purser_origin_map,
        &mut purser_pass.purser_sources,
        purser_relay.courier_relay_emptying,
    );
    let purser_drain = disposition::purser_drain_read(&purser_pass.purser_sources);
    let mut purser_tabs: Vec<[u8; 16]> = purser_releases
        .iter()
        .map(|(purser_tab, _, _)| *purser_tab)
        .collect();
    purser_tabs.extend(purser_drain.iter().map(|(purser_tab, _)| *purser_tab));
    let lading_plan =
        relay::purser_disposition_build(purser_titles, purser_releases, purser_pass.purser_sources);
    let lading_disposition =
        LadingContract::lading_relay_run(&LadingWork, purser_rack.purser_lading, &lading_plan);
    if lading_disposition.lading_summary_count > 0 {
        relay::purser_tabs_append(purser_summary, purser_tabs);
    }
    relay::purser_summary_add(purser_summary, lading_disposition);
    relay::purser_tabs_append(
        purser_summary,
        ConvoyWork.convoy_drain_clear(
            purser_rack.purser_quire,
            purser_rack.purser_lading,
            purser_rack.purser_covey,
            &purser_rack.purser_supply.wayfinder_entrance,
            &purser_drain,
        ),
    );
    purser_batches.extend(
        LadingContract::lading_cohort_read(&LadingWork, purser_rack.purser_lading)
            .into_iter()
            .map(|(purser_batch, _)| purser_batch),
    );
    ImprimaturContract::imprimatur_state_clear(
        &ImprimaturWork,
        purser_rack.purser_imprimatur,
        &purser_batches,
    );
    if purser_summary.courier_summary_addition > 0
        || !purser_summary.courier_summary_arrival.is_empty()
    {
        return;
    }
    let mut courier_rack = relay::purser_rack_build(purser_rack);
    CourierWork.courier_seal_run(
        &mut courier_rack,
        (&purser_list, purser_relay),
        &purser_chains,
        purser_summary,
    );
}

fn purser_keys_build(
    purser_items: &[SortieRelayItem],
    wayfinder_entrance: &cadroue_application::wayfinder::WayfinderEntrance,
) -> BTreeMap<String, String> {
    let mut purser_keys = BTreeMap::new();
    for purser_item in purser_items {
        for purser_path in purser_item
            .sortie_relay_source
            .iter()
            .chain(core::iter::once(&purser_item.sortie_relay_output))
        {
            if !purser_keys.contains_key(purser_path.as_str()) {
                let purser_key =
                    WayfinderContract::wayfinder_key_read(wayfinder_entrance, purser_path);
                purser_keys.insert(purser_path.clone(), purser_key);
            }
        }
    }
    purser_keys
}
