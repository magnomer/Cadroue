use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

use super::disposition;
use crate::courier::contract::{
    CourierRack, CourierRelayArrival, CourierRelayComposition, CourierRelaySummary,
    CourierRelayTrace, CourierTraceEvent,
};
use crate::lading::contract::{
    LadingRelayComposition, LadingRelayLevel, LadingRelayRefusal, LadingRelayState,
    LadingRelaySummary,
};
use crate::purser::contract::PurserRack;
use crate::quire::contract::QuireTitle;
use crate::sortie::contract::{SORTIE_FINISH_TARGET, SortieChain, SortieRelayItem};

pub(super) fn purser_rack_build<'purser>(
    purser_rack: &'purser mut PurserRack<'_>,
) -> CourierRack<'purser> {
    CourierRack {
        courier_quire: purser_rack.purser_quire,
        courier_lading: purser_rack.purser_lading,
        courier_weir: purser_rack.purser_weir,
        courier_sortie: purser_rack.purser_sortie,
        courier_covey: purser_rack.purser_covey,
        courier_itinerary: purser_rack.purser_itinerary,
        courier_imprimatur: purser_rack.purser_imprimatur,
        courier_formulary: purser_rack.purser_formulary,
    }
}

#[derive(Default)]
pub(super) struct PurserPassState<'relay> {
    pub(super) purser_sources: Vec<([u8; 16], Vec<String>, bool)>,
    pub(super) purser_outputs: Vec<([u8; 16], [u8; 16], [u8; 16], String)>,
    pub(super) purser_list: Vec<&'relay SortieRelayItem>,
}

pub(super) fn purser_batches_read(purser_items: &[SortieRelayItem]) -> BTreeSet<[u8; 16]> {
    purser_items
        .iter()
        .map(|purser_item| purser_item.sortie_relay_batch)
        .filter(|purser_batch| *purser_batch != [0; 16])
        .collect()
}

pub(super) fn purser_chain_find<'chain>(
    purser_chains: &'chain BTreeMap<[u8; 16], Option<SortieChain>>,
    purser_batch: [u8; 16],
) -> Option<&'chain SortieChain> {
    purser_chains.get(&purser_batch).and_then(Option::as_ref)
}

pub(super) fn purser_titles_build(quire_titles: &[QuireTitle]) -> BTreeMap<[u8; 16], String> {
    quire_titles
        .iter()
        .map(|quire_title| {
            (
                quire_title.quire_tab.quire_identity,
                quire_title.quire_tab.quire_name.clone().unwrap_or_default(),
            )
        })
        .collect()
}

pub(super) fn purser_caution_add(
    purser_traces: &mut Vec<CourierRelayTrace>,
    purser_event: CourierTraceEvent,
) {
    purser_traces.push(CourierRelayTrace {
        courier_trace_level: LadingRelayLevel::LadingRelayCaution,
        courier_trace_event: purser_event,
    });
}

pub(super) fn purser_summary_add(
    purser_summary: &mut CourierRelaySummary,
    purser_part: LadingRelaySummary,
) {
    purser_summary.courier_summary_count += purser_part.lading_summary_count;
    purser_summary
        .courier_summary_trace
        .extend(
            purser_part
                .lading_summary_trace
                .into_iter()
                .map(|lading_trace| CourierRelayTrace {
                    courier_trace_level: lading_trace.lading_trace_level,
                    courier_trace_event: CourierTraceEvent::CourierTraceIntake(
                        lading_trace.lading_trace_event,
                    ),
                }),
        );
}

pub(super) fn purser_delivery_build(
    lading_relay_title: BTreeMap<[u8; 16], String>,
    lading_relay_output: Vec<([u8; 16], [u8; 16], [u8; 16], String)>,
) -> LadingRelayComposition {
    LadingRelayComposition {
        lading_relay_title,
        lading_relay_item: Vec::new(),
        lading_relay_source: Vec::new(),
        lading_relay_output,
    }
}

pub(super) fn purser_disposition_build(
    lading_relay_title: BTreeMap<[u8; 16], String>,
    lading_relay_item: Vec<([u8; 16], Vec<String>, [u8; 16])>,
    lading_relay_source: Vec<([u8; 16], Vec<String>, bool)>,
) -> LadingRelayComposition {
    LadingRelayComposition {
        lading_relay_title,
        lading_relay_item,
        lading_relay_source,
        lading_relay_output: Vec::new(),
    }
}

pub(super) fn purser_arrival_build(purser_item: &SortieRelayItem) -> CourierRelayArrival {
    CourierRelayArrival {
        courier_arrival_tab: purser_item.sortie_relay_target,
        courier_arrival_batch: purser_item.sortie_relay_batch,
        courier_arrival_path: purser_item.sortie_relay_output.clone(),
    }
}

pub(super) fn purser_tabs_append(
    purser_summary: &mut CourierRelaySummary,
    purser_tabs: Vec<[u8; 16]>,
) {
    for purser_tab in purser_tabs {
        if !purser_summary.courier_summary_tabs.contains(&purser_tab) {
            purser_summary.courier_summary_tabs.push(purser_tab);
        }
    }
}

pub(super) fn purser_state_clear(
    lading_state: &mut LadingRelayState,
    purser_items: &[SortieRelayItem],
) -> (BTreeSet<[u8; 16]>, Vec<[u8; 16]>) {
    let purser_works: BTreeSet<[u8; 16]> = purser_items
        .iter()
        .map(|purser_item| purser_item.sortie_relay_work)
        .collect();
    lading_state
        .lading_relay_receipt
        .retain(|purser_work| purser_works.contains(purser_work));
    lading_state
        .lading_relay_omission
        .retain(|purser_work| purser_works.contains(purser_work));
    lading_state
        .lading_relay_notice
        .retain(|purser_work, _| purser_works.contains(purser_work));
    let purser_batches = purser_batches_read(purser_items);
    lading_state
        .lading_relay_provenance
        .retain(|purser_work, _| purser_works.contains(purser_work));
    lading_state
        .lading_relay_discharge
        .retain(|purser_work| purser_works.contains(purser_work));
    lading_state
        .lading_relay_trail
        .retain(|(purser_batch, _), _| purser_batches.contains(purser_batch));
    let purser_departure: Vec<[u8; 16]> = lading_state
        .lading_relay_batch
        .iter()
        .copied()
        .filter(|purser_batch| !purser_batches.contains(purser_batch))
        .collect();
    lading_state.lading_relay_batch = purser_batches.clone();
    (purser_batches, purser_departure)
}

pub(super) fn purser_label_read(purser_item: &SortieRelayItem) -> &str {
    if purser_item.sortie_relay_output.is_empty() {
        purser_item
            .sortie_relay_source
            .first()
            .map(String::as_str)
            .unwrap_or_default()
    } else {
        &purser_item.sortie_relay_output
    }
}

pub(super) fn purser_items_filter(
    purser_items: &[SortieRelayItem],
    purser_faults: &BTreeSet<[u8; 16]>,
) -> Vec<SortieRelayItem> {
    purser_items
        .iter()
        .filter(|purser_item| !purser_faults.contains(&purser_item.sortie_relay_batch))
        .cloned()
        .collect()
}

pub(super) fn purser_item_sort<'relay>(
    lading_state: &mut LadingRelayState,
    purser_chains: &mut BTreeMap<[u8; 16], Option<SortieChain>>,
    purser_faults: &BTreeSet<[u8; 16]>,
    purser_keys: &BTreeMap<String, String>,
    purser_relay: &'relay CourierRelayComposition<'_>,
    (purser_item, purser_name): (&'relay SortieRelayItem, &str),
    purser_pass: &mut PurserPassState<'relay>,
    purser_traces: &mut Vec<CourierRelayTrace>,
) -> Option<(bool, [u8; 16])> {
    let purser_work = purser_item.sortie_relay_work;
    let purser_batch = purser_item.sortie_relay_batch;
    if !purser_item.sortie_relay_completion
        || purser_item.sortie_relay_target == [0; 16]
        || purser_faults.contains(&purser_batch)
        || lading_state.lading_relay_receipt.contains(&purser_work)
        || lading_state.lading_relay_omission.contains(&purser_work)
    {
        return None;
    }
    let purser_tracking = purser_chain_find(purser_chains, purser_batch).is_some();
    if !purser_owner_check(purser_item, purser_relay, purser_tracking) {
        return None;
    }
    if purser_item.sortie_relay_target == SORTIE_FINISH_TARGET {
        return purser_finish_apply(
            purser_chains,
            lading_state,
            purser_item,
            purser_name,
            purser_traces,
        )
        .then_some((false, purser_batch));
    }
    if !purser_item.sortie_relay_existence {
        purser_omission_record(lading_state, purser_work, purser_name, purser_traces);
        return None;
    }
    if purser_stage_match(purser_chains, purser_batch, purser_item.sortie_relay_target) {
        let purser_origin = purser_origin_resolve(
            purser_chain_find(purser_chains, purser_batch),
            purser_item.sortie_relay_tab,
        );
        return Some((true, purser_origin));
    }
    if disposition::purser_cycle_check(lading_state, purser_item, purser_keys) {
        lading_state.lading_relay_omission.insert(purser_work);
        purser_caution_add(
            purser_traces,
            CourierTraceEvent::CourierTraceCycle {
                courier_event_tab: purser_item.sortie_relay_target,
            },
        );
        return None;
    }
    purser_pass.purser_outputs.push((
        purser_work,
        purser_batch,
        purser_item.sortie_relay_target,
        purser_item.sortie_relay_output.clone(),
    ));
    purser_pass.purser_list.push(purser_item);
    None
}

fn purser_owner_check(
    purser_item: &SortieRelayItem,
    purser_relay: &CourierRelayComposition<'_>,
    purser_tracking: bool,
) -> bool {
    let (purser_host, purser_stamp) = (
        purser_relay.courier_relay_host,
        purser_relay.courier_relay_stamp,
    );
    if purser_item.sortie_relay_pid == purser_host
        && (purser_item.sortie_relay_stamp == 0
            || purser_stamp == 0
            || purser_item.sortie_relay_stamp == purser_stamp)
    {
        return true;
    }
    purser_tracking && purser_item.sortie_relay_absence
}

pub(super) fn purser_origin_resolve(
    sortie_chain: Option<&SortieChain>,
    purser_source: [u8; 16],
) -> [u8; 16] {
    sortie_chain
        .and_then(|sortie_chain| {
            sortie_chain
                .sortie_chain_stage
                .iter()
                .find(|sortie_stage| sortie_stage.sortie_stage_key == purser_source)
        })
        .map(|sortie_stage| sortie_stage.sortie_stage_tab)
        .unwrap_or(purser_source)
}

fn purser_finish_apply(
    purser_chains: &mut BTreeMap<[u8; 16], Option<SortieChain>>,
    lading_state: &mut LadingRelayState,
    purser_item: &SortieRelayItem,
    purser_name: &str,
    purser_traces: &mut Vec<CourierRelayTrace>,
) -> bool {
    let purser_work = purser_item.sortie_relay_work;
    let purser_batch = purser_item.sortie_relay_batch;
    let mut purser_persistence = false;
    if let Some(Some(sortie_chain)) = purser_chains.get_mut(&purser_batch) {
        if !sortie_chain.sortie_chain_receipt.insert(purser_work) {
            return false;
        }
        purser_persistence = true;
    }
    lading_state.lading_relay_receipt.insert(purser_work);
    purser_traces.push(CourierRelayTrace {
        courier_trace_level: LadingRelayLevel::LadingRelayInfo,
        courier_trace_event: CourierTraceEvent::CourierTraceCompletion {
            courier_event_name: String::from(purser_name),
        },
    });
    purser_persistence
}

fn purser_stage_match(
    purser_chains: &BTreeMap<[u8; 16], Option<SortieChain>>,
    purser_batch: [u8; 16],
    purser_target: [u8; 16],
) -> bool {
    purser_chain_find(purser_chains, purser_batch).is_some_and(|sortie_chain| {
        sortie_chain
            .sortie_chain_stage
            .iter()
            .any(|sortie_stage| sortie_stage.sortie_stage_key == purser_target)
    })
}

fn purser_omission_record(
    lading_state: &mut LadingRelayState,
    purser_work: [u8; 16],
    purser_name: &str,
    purser_traces: &mut Vec<CourierRelayTrace>,
) {
    lading_state.lading_relay_omission.insert(purser_work);
    if lading_state.lading_relay_notice.get(&purser_work)
        != Some(&LadingRelayRefusal::LadingRelayOmission)
    {
        lading_state
            .lading_relay_notice
            .insert(purser_work, LadingRelayRefusal::LadingRelayOmission);
        purser_caution_add(
            purser_traces,
            CourierTraceEvent::CourierTraceUnavailability {
                courier_event_name: String::from(purser_name),
            },
        );
    }
}
