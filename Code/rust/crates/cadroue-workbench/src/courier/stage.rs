use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

use crate::convoy::contract::ConvoyRunResult;
use crate::courier::contract::{
    CourierRelayArrival, CourierRelayComposition, CourierRelaySummary, CourierRelayTrace,
    CourierTraceEvent,
};
use crate::courier::format;
use crate::imprimatur::contract::{ImprimaturEdge, ImprimaturItem};
use crate::quire::contract::{QuireKind, QuireTitle};
use crate::sluice::contract::SluiceRelaySummary;
use crate::sortie::contract::{
    SORTIE_FINISH_TARGET, SortieChain, SortieChainInput, SortieChainKind, SortieChainNaming,
    SortieChainStage, SortieRelayItem, SortieStageResult, SortieTarget,
};
use crate::weir::contract::WeirContent;

pub(super) fn courier_result_add(
    courier_summary: &mut CourierRelaySummary,
    sortie_result: SortieStageResult,
    courier_removal: Option<&mut Vec<String>>,
) {
    courier_summary.courier_summary_addition += sortie_result.sortie_stage_count;
    if let Some(courier_removal) = courier_removal {
        courier_removal.extend(sortie_result.sortie_stage_path);
    }
    courier_summary.courier_summary_trace.extend(
        sortie_result
            .sortie_stage_wording
            .into_iter()
            .map(|courier_event_detail| {
                format::courier_trace_build(CourierTraceEvent::CourierTraceStage {
                    courier_event_detail,
                })
            }),
    );
}

pub(super) fn courier_channel_add(
    courier_summary: &mut CourierRelaySummary,
    sluice_summary: SluiceRelaySummary,
) {
    courier_summary.courier_summary_count += sluice_summary.sluice_summary_count;
    for sluice_trace in &sluice_summary.sluice_summary_trace {
        use crate::sluice::contract::SluiceTraceEvent;
        if let SluiceTraceEvent::SluiceTraceDelivery {
            sluice_event_tab, ..
        }
        | SluiceTraceEvent::SluiceTraceRemoval {
            sluice_event_tab, ..
        } = &sluice_trace.sluice_trace_event
        {
            courier_summary.courier_summary_tabs.push(*sluice_event_tab);
        }
    }
    courier_summary.courier_summary_trace.extend(
        sluice_summary
            .sluice_summary_trace
            .into_iter()
            .map(|sluice_trace| CourierRelayTrace {
                courier_trace_level: sluice_trace.sluice_trace_level,
                courier_trace_event: CourierTraceEvent::CourierTraceChannel(
                    sluice_trace.sluice_trace_event,
                ),
            }),
    );
    courier_summary.courier_summary_arrival.extend(
        sluice_summary
            .sluice_summary_arrival
            .into_iter()
            .map(|sluice_arrival| CourierRelayArrival {
                courier_arrival_tab: sluice_arrival.sluice_arrival_tab,
                courier_arrival_batch: sluice_arrival.sluice_arrival_batch,
                courier_arrival_path: sluice_arrival.sluice_arrival_path,
            }),
    );
}

pub(super) fn courier_stage_prepare(
    sortie_chain: &SortieChain,
    sortie_key: [u8; 16],
) -> Option<(SortieChainStage, Vec<String>)> {
    let sortie_stage = courier_stage_find(sortie_chain, sortie_key)?;
    let sortie_inputs: Vec<String> = sortie_stage
        .sortie_stage_input
        .iter()
        .map(|courier_entry| courier_entry.sortie_input_path.clone())
        .collect();
    (!sortie_inputs.is_empty()).then(|| (sortie_stage.clone(), sortie_inputs))
}

pub(super) fn courier_keys_read(sortie_chain: &SortieChain) -> Vec<[u8; 16]> {
    sortie_chain
        .sortie_chain_stage
        .iter()
        .map(|sortie_stage| sortie_stage.sortie_stage_key)
        .collect()
}

pub(super) fn courier_rules_read(sortie_stage: &SortieChainStage) -> Vec<([u8; 16], WeirContent)> {
    sortie_stage
        .sortie_stage_rule
        .iter()
        .map(|sortie_rule| {
            (
                sortie_rule.sortie_rule_target,
                sortie_rule.sortie_rule_content.clone(),
            )
        })
        .collect()
}

pub(super) fn courier_stage_read(sortie_chain: &SortieChain) -> Vec<[u8; 16]> {
    sortie_chain
        .sortie_chain_stage
        .iter()
        .filter(|sortie_stage| {
            sortie_stage.sortie_stage_automation
                && sortie_stage.sortie_stage_kind == SortieChainKind::SortieChainCombination
                && !sortie_stage.sortie_stage_input.is_empty()
        })
        .map(|sortie_stage| sortie_stage.sortie_stage_key)
        .collect()
}

pub(super) fn courier_stage_select(
    courier_chains: &BTreeMap<[u8; 16], Option<SortieChain>>,
    courier_batch: [u8; 16],
    courier_work: [u8; 16],
    courier_target: [u8; 16],
) -> Option<SortieChainStage> {
    courier_chains
        .get(&courier_batch)
        .and_then(Option::as_ref)
        .and_then(|sortie_chain| {
            (!sortie_chain.sortie_chain_receipt.contains(&courier_work))
                .then(|| courier_stage_find(sortie_chain, courier_target).cloned())
                .flatten()
        })
}

pub(super) fn courier_kind_convert(quire_kind: QuireKind) -> Option<SortieChainKind> {
    match quire_kind {
        QuireKind::QuireKindDivision => Some(SortieChainKind::SortieChainDivision),
        QuireKind::QuireKindEdit => Some(SortieChainKind::SortieChainEdit),
        QuireKind::QuireKindFix => Some(SortieChainKind::SortieChainFix),
        QuireKind::QuireKindAudio => Some(SortieChainKind::SortieChainAudio),
        QuireKind::QuireKindConversion => Some(SortieChainKind::SortieChainConversion),
        QuireKind::QuireKindMerger => Some(SortieChainKind::SortieChainCombination),
        QuireKind::QuireKindChannel => Some(SortieChainKind::SortieChainChannel),
        QuireKind::QuireKindBatch => None,
    }
}

fn courier_target_format(sortie_target: SortieTarget) -> [u8; 16] {
    match sortie_target {
        SortieTarget::SortieTargetAbsence => [0; 16],
        SortieTarget::SortieTargetEnding => SORTIE_FINISH_TARGET,
        SortieTarget::SortieTargetTab(courier_tab) => courier_tab,
    }
}

fn courier_stage_find(
    sortie_chain: &SortieChain,
    courier_key: [u8; 16],
) -> Option<&SortieChainStage> {
    sortie_chain
        .sortie_chain_stage
        .iter()
        .find(|sortie_stage| sortie_stage.sortie_stage_key == courier_key)
}

fn courier_stage_seek(
    sortie_chain: &mut SortieChain,
    courier_key: [u8; 16],
) -> Option<&mut SortieChainStage> {
    sortie_chain
        .sortie_chain_stage
        .iter_mut()
        .find(|sortie_stage| sortie_stage.sortie_stage_key == courier_key)
}

pub(super) fn courier_input_add(
    sortie_chain: &mut SortieChain,
    courier_key: [u8; 16],
    courier_path: String,
    courier_stage: [u8; 16],
) {
    if let Some(sortie_stage) = courier_stage_seek(sortie_chain, courier_key)
        && !sortie_stage.sortie_stage_input.iter().any(|courier_entry| {
            courier_entry
                .sortie_input_path
                .eq_ignore_ascii_case(&courier_path)
        })
    {
        sortie_stage.sortie_stage_input.push(SortieChainInput {
            sortie_input_path: courier_path,
            sortie_input_stage: courier_stage,
        });
    }
}

pub(super) fn courier_input_clear(
    sortie_chain: &mut SortieChain,
    courier_key: [u8; 16],
    courier_paths: &[String],
) {
    if let Some(sortie_stage) = courier_stage_seek(sortie_chain, courier_key) {
        sortie_stage.sortie_stage_input.retain(|courier_entry| {
            !courier_paths.iter().any(|courier_path| {
                courier_entry
                    .sortie_input_path
                    .eq_ignore_ascii_case(courier_path)
            })
        });
    }
}

pub(super) fn courier_entry_check(
    courier_items: &[SortieRelayItem],
    courier_batch: [u8; 16],
    courier_key: [u8; 16],
    courier_path: &str,
) -> bool {
    courier_items.iter().any(|courier_item| {
        courier_item.sortie_relay_batch == courier_batch
            && courier_item.sortie_relay_tab == courier_key
            && courier_item
                .sortie_relay_source
                .iter()
                .any(|courier_source| courier_source.eq_ignore_ascii_case(courier_path))
    })
}

pub(super) fn courier_edge_build(sortie_chain: &SortieChain) -> Vec<ImprimaturEdge> {
    sortie_chain
        .sortie_chain_stage
        .iter()
        .flat_map(|sortie_stage| {
            core::iter::once(sortie_stage.sortie_stage_target)
                .chain(sortie_stage.sortie_stage_branch.iter().copied())
                .filter(|&courier_edge| {
                    courier_edge != [0; 16] && courier_edge != SORTIE_FINISH_TARGET
                })
                .map(|imprimatur_edge_target| ImprimaturEdge {
                    imprimatur_edge_source: sortie_stage.sortie_stage_key,
                    imprimatur_edge_target,
                })
        })
        .collect()
}

pub(super) fn courier_route_build(
    sortie_routes: &[([u8; 16], SortieTarget, bool)],
    weir_routes: &[([u8; 16], [u8; 16])],
) -> Vec<ImprimaturEdge> {
    let mut courier_edges: Vec<ImprimaturEdge> = sortie_routes
        .iter()
        .filter(|(_, _, courier_flag)| *courier_flag)
        .filter_map(|&(courier_tab, sortie_target, _)| match sortie_target {
            SortieTarget::SortieTargetTab(courier_destination) => Some(ImprimaturEdge {
                imprimatur_edge_source: courier_tab,
                imprimatur_edge_target: courier_destination,
            }),
            _ => None,
        })
        .collect();
    for &(imprimatur_edge_source, imprimatur_edge_target) in weir_routes {
        if !sortie_routes.iter().any(|&(courier_tab, _, courier_flag)| {
            courier_flag && courier_tab == imprimatur_edge_source
        }) || imprimatur_edge_target == [0; 16]
            || imprimatur_edge_target == SORTIE_FINISH_TARGET
        {
            continue;
        }
        let courier_edge = ImprimaturEdge {
            imprimatur_edge_source,
            imprimatur_edge_target,
        };
        if !courier_edges.contains(&courier_edge) {
            courier_edges.push(courier_edge);
        }
    }
    courier_edges
}

pub(super) fn courier_item_build(
    courier_items: &[SortieRelayItem],
    courier_host: i32,
    courier_stamp: i64,
) -> Vec<ImprimaturItem> {
    courier_items
        .iter()
        .map(|courier_item| ImprimaturItem {
            imprimatur_item_work: courier_item.sortie_relay_work,
            imprimatur_item_batch: courier_item.sortie_relay_batch,
            imprimatur_item_target: courier_item.sortie_relay_target,
            imprimatur_item_output: courier_item.sortie_relay_output.clone(),
            imprimatur_item_completion: courier_item.sortie_relay_completion,
            imprimatur_item_ending: courier_item.sortie_relay_ending,
            imprimatur_item_owner: courier_item.sortie_relay_pid == courier_host
                && (courier_item.sortie_relay_stamp == 0
                    || courier_stamp == 0
                    || courier_item.sortie_relay_stamp == courier_stamp),
        })
        .collect()
}

pub(super) fn courier_stage_build(
    courier_tab: [u8; 16],
    sortie_stage_kind: SortieChainKind,
    quire_titles: &[QuireTitle],
    sortie_target: SortieTarget,
) -> SortieChainStage {
    SortieChainStage {
        sortie_stage_key: courier_tab,
        sortie_stage_tab: courier_tab,
        sortie_stage_kind,
        sortie_stage_title: format::courier_title_find(quire_titles, courier_tab),
        sortie_stage_automation: true,
        sortie_stage_selection: None,
        sortie_stage_grouping: false,
        sortie_stage_strictness: true,
        sortie_stage_naming: SortieChainNaming::SortieChainBase,
        sortie_stage_target: courier_target_format(sortie_target),
        sortie_stage_branch: Vec::new(),
        sortie_stage_rule: Vec::new(),
        sortie_stage_input: Vec::new(),
    }
}

pub(super) fn courier_merger_add(
    courier_summary: &mut CourierRelaySummary,
    convoy_result: ConvoyRunResult,
) -> usize {
    courier_summary.courier_summary_addition += convoy_result.convoy_run_count;
    courier_summary
        .courier_summary_trace
        .extend(
            convoy_result
                .convoy_run_trace
                .into_iter()
                .map(|convoy_trace| CourierRelayTrace {
                    courier_trace_level: convoy_trace.convoy_trace_level,
                    courier_trace_event: CourierTraceEvent::CourierTraceCombination(
                        convoy_trace.convoy_trace_event,
                    ),
                }),
        );
    convoy_result.convoy_run_count
}

pub(super) fn courier_cohort_prepare(
    courier_items: &[SortieRelayItem],
    courier_relay: &CourierRelayComposition<'_>,
    courier_chains: &BTreeMap<[u8; 16], Option<SortieChain>>,
    courier_receipt: &BTreeSet<[u8; 16]>,
) -> (Vec<ImprimaturItem>, BTreeSet<[u8; 16]>) {
    let mut imprimatur_items = courier_item_build(
        courier_items,
        courier_relay.courier_relay_host,
        courier_relay.courier_relay_stamp,
    );
    for imprimatur_item in &mut imprimatur_items {
        if let Some(Some(sortie_chain)) = courier_chains.get(&imprimatur_item.imprimatur_item_batch)
            && let Some(sortie_stage) =
                courier_stage_find(sortie_chain, imprimatur_item.imprimatur_item_target)
        {
            imprimatur_item.imprimatur_item_target = sortie_stage.sortie_stage_tab;
        }
    }
    let mut imprimatur_receipts = courier_receipt.clone();
    for sortie_chain in courier_chains.values().flatten() {
        imprimatur_receipts.extend(sortie_chain.sortie_chain_receipt.iter().copied());
    }
    (imprimatur_items, imprimatur_receipts)
}
