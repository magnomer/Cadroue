use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

use crate::courier::contract::{
    CourierRelayArrival, CourierRelayComposition, CourierRelaySummary, CourierTraceEvent,
};
use crate::courier::{format as courier_format, stage};
use crate::imprimatur::contract::{ImprimaturEdge, ImprimaturItem};
use crate::lading::contract::{LadingRelayRefusal, LadingRelayState};
use crate::sluice::contract::SluiceRelayArrival;
use crate::sortie::contract::{SortieChain, SortieChainKind, SortieChainStage, SortieRelayItem};
use crate::weir::contract::{WeirAnswer, WeirContent};

pub(super) struct CourierContext<'courier> {
    pub(super) courier_item: &'courier SortieRelayItem,
    pub(super) courier_items: &'courier [SortieRelayItem],
    pub(super) courier_relay: &'courier CourierRelayComposition<'courier>,
    pub(super) courier_chains: &'courier mut BTreeMap<[u8; 16], Option<SortieChain>>,
    pub(super) courier_table: &'courier mut BTreeSet<[u8; 16]>,
    pub(super) courier_summary: &'courier mut CourierRelaySummary,
}

fn courier_chain_find<'courier>(
    courier_context: &'courier mut CourierContext<'_>,
) -> Option<&'courier mut SortieChain> {
    let courier_batch = courier_context.courier_item.sortie_relay_batch;
    courier_context
        .courier_chains
        .get_mut(&courier_batch)
        .and_then(Option::as_mut)
}

pub(super) fn courier_arrival_build(courier_arrival: &CourierRelayArrival) -> SluiceRelayArrival {
    SluiceRelayArrival {
        sluice_arrival_tab: courier_arrival.courier_arrival_tab,
        sluice_arrival_batch: courier_arrival.courier_arrival_batch,
        sluice_arrival_path: courier_arrival.courier_arrival_path.clone(),
    }
}

pub(super) fn courier_stage_find(
    courier_context: &CourierContext<'_>,
    courier_target: [u8; 16],
) -> Option<SortieChainStage> {
    stage::courier_stage_select(
        courier_context.courier_chains,
        courier_context.courier_item.sortie_relay_batch,
        courier_context.courier_item.sortie_relay_work,
        courier_target,
    )
}

pub(super) fn courier_cycle_record(
    lading_state: &mut LadingRelayState,
    courier_target: [u8; 16],
    courier_tab: [u8; 16],
    courier_context: &mut CourierContext<'_>,
) -> bool {
    let courier_item = courier_context.courier_item;
    let Some(sortie_chain) = courier_context
        .courier_chains
        .get_mut(&courier_item.sortie_relay_batch)
        .and_then(Option::as_mut)
    else {
        return false;
    };
    if !courier_cycle_check(
        lading_state,
        courier_context.courier_table,
        courier_item,
        courier_target,
    ) {
        return false;
    }
    sortie_chain
        .sortie_chain_receipt
        .insert(courier_item.sortie_relay_work);
    courier_format::courier_trace_add(
        courier_context.courier_summary,
        CourierTraceEvent::CourierTraceCycle {
            courier_event_tab: courier_tab,
        },
    );
    true
}

fn courier_cycle_check(
    lading_state: &mut LadingRelayState,
    courier_table: &mut BTreeSet<[u8; 16]>,
    courier_item: &SortieRelayItem,
    courier_target: [u8; 16],
) -> bool {
    if courier_item.sortie_relay_tab != [0; 16] {
        courier_table.insert(courier_item.sortie_relay_tab);
    }
    if courier_table.insert(courier_target) {
        return false;
    }
    lading_state
        .lading_relay_receipt
        .insert(courier_item.sortie_relay_work);
    true
}

pub(super) fn courier_channel_prepare(
    courier_context: &CourierContext<'_>,
    sortie_stage: &SortieChainStage,
) -> (Vec<[u8; 16]>, Vec<([u8; 16], WeirContent)>) {
    let courier_keys = courier_context
        .courier_chains
        .get(&courier_context.courier_item.sortie_relay_batch)
        .and_then(Option::as_ref)
        .map(stage::courier_keys_read)
        .unwrap_or_default();
    (courier_keys, stage::courier_rules_read(sortie_stage))
}

pub(super) fn courier_channel_apply(
    courier_context: &mut CourierContext<'_>,
    courier_key: [u8; 16],
    weir_answer: &WeirAnswer,
) -> Option<[u8; 16]> {
    for courier_fault in &weir_answer.weir_answer_fault {
        courier_format::courier_trace_add(
            courier_context.courier_summary,
            CourierTraceEvent::CourierTraceFault {
                courier_event_pattern: courier_fault.weir_fault_pattern.clone(),
                courier_event_message: courier_fault.weir_fault_message.clone(),
            },
        );
    }
    let courier_destination = weir_answer.weir_answer_target?;
    let courier_item = courier_context.courier_item;
    if let Some(sortie_chain) = courier_chain_find(courier_context) {
        stage::courier_input_add(
            sortie_chain,
            courier_key,
            courier_item.sortie_relay_output.clone(),
            courier_item.sortie_relay_tab,
        );
    }
    Some(courier_destination)
}

pub(super) fn courier_channel_clear(
    courier_context: &mut CourierContext<'_>,
    courier_key: [u8; 16],
) {
    let courier_item = courier_context.courier_item;
    if let Some(sortie_chain) = courier_chain_find(courier_context) {
        stage::courier_input_clear(
            sortie_chain,
            courier_key,
            core::slice::from_ref(&courier_item.sortie_relay_output),
        );
    }
}

pub(super) fn courier_delivery_accept(
    lading_state: &mut LadingRelayState,
    sortie_stage: &SortieChainStage,
    courier_name: &str,
    courier_seal: bool,
    courier_delivery: Result<bool, LadingRelayRefusal>,
    courier_context: &mut CourierContext<'_>,
) -> bool {
    let courier_item = courier_context.courier_item;
    if !courier_seal
        || !matches!(
            courier_delivery,
            Err(LadingRelayRefusal::LadingRelayAbsence)
        )
    {
        let courier_receipt = courier_format::courier_delivery_record(
            lading_state,
            courier_item.sortie_relay_work,
            sortie_stage.sortie_stage_tab,
            courier_name,
            courier_delivery,
            &mut courier_context.courier_summary.courier_summary_trace,
        );
        if !courier_receipt {
            return false;
        }
        courier_context.courier_summary.courier_summary_count += 1;
    }
    let Some(sortie_chain) = courier_chain_find(courier_context) else {
        return false;
    };
    if courier_seal {
        stage::courier_input_add(
            sortie_chain,
            sortie_stage.sortie_stage_key,
            courier_item.sortie_relay_output.clone(),
            courier_item.sortie_relay_tab,
        );
    }
    sortie_chain
        .sortie_chain_receipt
        .insert(courier_item.sortie_relay_work);
    true
}

pub(super) fn courier_stage_check(
    sortie_stage: &SortieChainStage,
    courier_name: &str,
    courier_context: &mut CourierContext<'_>,
) -> bool {
    if !sortie_stage.sortie_stage_automation {
        courier_format::courier_trace_add(
            courier_context.courier_summary,
            CourierTraceEvent::CourierTraceRespite {
                courier_event_tab: sortie_stage.sortie_stage_tab,
            },
        );
        return false;
    }
    if sortie_stage.sortie_stage_kind == SortieChainKind::SortieChainChannel {
        courier_format::courier_trace_add(
            courier_context.courier_summary,
            CourierTraceEvent::CourierTraceHold {
                courier_event_name: String::from(courier_name),
                courier_event_tab: sortie_stage.sortie_stage_tab,
            },
        );
        return false;
    }
    true
}

pub(super) fn courier_barrier_read(
    sortie_chain: &SortieChain,
    courier_items: &[SortieRelayItem],
    courier_relay: &CourierRelayComposition<'_>,
) -> (Vec<ImprimaturEdge>, Vec<ImprimaturItem>) {
    (
        stage::courier_edge_build(sortie_chain),
        stage::courier_item_build(
            courier_items,
            courier_relay.courier_relay_host,
            courier_relay.courier_relay_stamp,
        ),
    )
}

pub(super) fn courier_input_sort(
    courier_items: &[SortieRelayItem],
    courier_batch: [u8; 16],
    sortie_stage: &SortieChainStage,
    courier_checks: Vec<(String, String, bool)>,
    courier_summary: &mut CourierRelaySummary,
) -> (Vec<String>, Vec<String>) {
    let (mut courier_list, mut courier_removal) = (Vec::new(), Vec::new());
    for (courier_path, courier_name, courier_presence) in courier_checks {
        if !courier_presence {
            courier_format::courier_trace_add(
                courier_summary,
                CourierTraceEvent::CourierTraceDrop {
                    courier_event_name: courier_name,
                    courier_event_tab: sortie_stage.sortie_stage_tab,
                },
            );
            courier_removal.push(courier_path);
        } else if !stage::courier_entry_check(
            courier_items,
            courier_batch,
            sortie_stage.sortie_stage_key,
            &courier_path,
        ) {
            courier_list.push(courier_path);
        }
    }
    (courier_list, courier_removal)
}

pub(super) fn courier_tabs_append(
    courier_summary: &mut CourierRelaySummary,
    courier_tabs: Vec<[u8; 16]>,
) {
    for courier_tab in courier_tabs {
        if !courier_summary.courier_summary_tabs.contains(&courier_tab) {
            courier_summary.courier_summary_tabs.push(courier_tab);
        }
    }
}
