use super::contract::*;
use crate::wharf::contract::{WharfItem, WharfItemOrder, WharfItemResult, WharfKind, WharfState};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

fn depot_origin_read(depot_entry: &DepotStoredEntry) -> [u8; 16] {
    match depot_entry.depot_metadata.depot_tab {
        DepotStoredFact::DepotValue(depot_tab) if depot_tab != [0; 16] => depot_tab,
        _ => match depot_entry.depot_metadata.depot_relay {
            DepotStoredFact::DepotValue(depot_relay) if depot_relay.depot_identity != [0; 16] => {
                depot_relay.depot_identity
            }
            _ => [0; 16],
        },
    }
}

pub(super) fn depot_sources_read(
    depot_snapshot: &DepotStoredSnapshot,
) -> (BTreeSet<[u8; 16]>, Vec<([u8; 16], &str)>) {
    let mut depot_seal_batch = BTreeSet::new();
    let mut depot_seal_list = Vec::new();
    for depot_entry in &depot_snapshot.depot_list {
        if !matches!(
            depot_entry.depot_item.wharf_run_state.wharf_state,
            WharfState::WharfPendingState | WharfState::WharfStateRunning
        ) {
            continue;
        }
        let depot_item = &depot_entry.depot_item;
        if depot_item.wharf_kind == WharfKind::WharfKindCombination {
            let depot_origin = depot_origin_read(depot_entry);
            if !depot_item.wharf_merge_sources.is_empty() {
                for depot_path in &depot_item.wharf_merge_sources {
                    if !depot_path.is_empty() {
                        depot_seal_list.push((depot_origin, depot_path.as_str()));
                    }
                }
            } else if !depot_item.wharf_source.is_empty() {
                depot_seal_list.push((depot_origin, depot_item.wharf_source.as_str()));
            }
        } else if depot_item.wharf_batch != [0; 16] {
            depot_seal_batch.insert(depot_item.wharf_batch);
        }
    }
    (depot_seal_batch, depot_seal_list)
}

pub(super) fn depot_seals_build(
    depot_seal_batch: BTreeSet<[u8; 16]>,
    depot_seal_pairs: Vec<([u8; 16], String)>,
) -> DepotSealTable {
    let mut depot_seal_source: BTreeMap<[u8; 16], BTreeSet<String>> = BTreeMap::new();
    for (depot_origin, depot_key) in depot_seal_pairs {
        depot_seal_source
            .entry(depot_origin)
            .or_default()
            .insert(depot_key);
    }
    DepotSealTable {
        depot_seal_batch,
        depot_seal_source,
    }
}

fn depot_tab_read(depot_origin: [u8; 16], depot_entry: &DepotWorkEntry) -> [u8; 16] {
    if depot_origin != [0; 16] {
        return depot_origin;
    }
    match depot_entry.depot_entry_metadata.depot_tab {
        DepotStoredFact::DepotValue(depot_tab) => depot_tab,
        _ => [0; 16],
    }
}

fn depot_seal_check(
    depot_seals: &DepotSealTable,
    depot_order_seal: bool,
    depot_origin: [u8; 16],
    depot_entry: &DepotWorkEntry,
    depot_key: &str,
) -> bool {
    if !depot_order_seal {
        return false;
    }
    if depot_entry.depot_entry_seal
        || (depot_entry.depot_entry_batch != [0; 16]
            && depot_seals
                .depot_seal_batch
                .contains(&depot_entry.depot_entry_batch))
    {
        return true;
    }
    let depot_tab = depot_tab_read(depot_origin, depot_entry);
    (depot_tab != [0; 16]
        && depot_seals
            .depot_seal_source
            .get(&depot_tab)
            .is_some_and(|depot_keys| depot_keys.contains(depot_key)))
        || depot_seals
            .depot_seal_source
            .get(&[0; 16])
            .is_some_and(|depot_keys| depot_keys.contains(depot_key))
}

fn depot_group_finish(
    depot_rows: &mut Vec<DepotWorkRow>,
    depot_drafts: &mut Vec<(WharfItemOrder, DepotMetadata, Option<usize>, Vec<usize>)>,
    depot_group_id: usize,
    depot_entries: Vec<(DepotWorkEntry, DepotRowState)>,
) {
    let depot_group_name = depot_entries
        .first()
        .and_then(|(depot_entry, _)| depot_entry.depot_entry_order.as_ref())
        .map(|wharf_order| alloc::sync::Arc::<str>::from(wharf_order.wharf_item_base.as_str()));
    let depot_rejection = depot_entries
        .iter()
        .any(|(_, depot_state)| *depot_state != DepotRowState::DepotRowAcceptance);
    let mut depot_order = None;
    let mut depot_indices = Vec::with_capacity(depot_entries.len());
    let mut depot_paths = Vec::with_capacity(depot_entries.len());
    for (depot_entry, depot_state) in depot_entries {
        if !depot_rejection && let Some(wharf_order) = depot_entry.depot_entry_order {
            depot_order = Some((wharf_order, depot_entry.depot_entry_metadata));
        }
        depot_indices.push(depot_rows.len());
        if depot_order.is_some() {
            depot_paths.push(depot_entry.depot_entry_path.clone());
        }
        depot_rows.push(DepotWorkRow {
            depot_row_ordinal: depot_entry.depot_entry_ordinal,
            depot_row_path: depot_entry.depot_entry_path,
            depot_row_group: depot_group_name.clone(),
            depot_row_state: match depot_state {
                DepotRowState::DepotRowAcceptance if depot_rejection => {
                    DepotRowState::DepotRowSibling
                }
                DepotRowState::DepotRowAcceptance if depot_order.is_none() => {
                    DepotRowState::DepotRowVacancy
                }
                _ => depot_state,
            },
        });
    }
    if let Some((mut wharf_order, depot_metadata)) = depot_order {
        wharf_order.wharf_item_sources = depot_paths;
        depot_drafts.push((
            wharf_order,
            depot_metadata,
            Some(depot_group_id),
            depot_indices,
        ));
    }
}

pub(super) fn depot_rows_build(
    depot_order: DepotWorkOrder,
    depot_states: Vec<DepotRowState>,
) -> (
    Vec<DepotWorkRow>,
    Vec<(WharfItemOrder, DepotMetadata, Option<usize>, Vec<usize>)>,
) {
    let mut depot_rows = Vec::with_capacity(depot_states.len());
    let mut depot_drafts: Vec<(WharfItemOrder, DepotMetadata, Option<usize>, Vec<usize>)> =
        Vec::new();
    let mut depot_current_group: Option<(usize, Vec<(DepotWorkEntry, DepotRowState)>)> = None;
    for (depot_entry, depot_state) in depot_order
        .depot_order_entries
        .into_iter()
        .zip(depot_states)
    {
        if let Some(depot_group_id) = depot_entry.depot_entry_group {
            match &mut depot_current_group {
                Some((depot_current, depot_list)) if *depot_current == depot_group_id => {
                    depot_list.push((depot_entry, depot_state));
                }
                _ => {
                    if let Some((depot_group_key, depot_list)) = depot_current_group.take() {
                        depot_group_finish(
                            &mut depot_rows,
                            &mut depot_drafts,
                            depot_group_key,
                            depot_list,
                        );
                    }
                    depot_current_group =
                        Some((depot_group_id, alloc::vec![(depot_entry, depot_state)]));
                }
            }
            continue;
        }
        if let Some((depot_group_key, depot_list)) = depot_current_group.take() {
            depot_group_finish(
                &mut depot_rows,
                &mut depot_drafts,
                depot_group_key,
                depot_list,
            );
        }
        let depot_row_state = if depot_state != DepotRowState::DepotRowAcceptance {
            depot_state
        } else if let Some(wharf_order) = depot_entry.depot_entry_order {
            depot_drafts.push((
                wharf_order,
                depot_entry.depot_entry_metadata,
                None,
                alloc::vec![depot_rows.len()],
            ));
            DepotRowState::DepotRowAcceptance
        } else {
            DepotRowState::DepotRowVacancy
        };
        depot_rows.push(DepotWorkRow {
            depot_row_ordinal: depot_entry.depot_entry_ordinal,
            depot_row_path: depot_entry.depot_entry_path,
            depot_row_group: None,
            depot_row_state,
        });
    }
    if let Some((depot_group_key, depot_list)) = depot_current_group {
        depot_group_finish(
            &mut depot_rows,
            &mut depot_drafts,
            depot_group_key,
            depot_list,
        );
    }
    (depot_rows, depot_drafts)
}

pub(super) fn depot_state_select(
    depot_seals: &DepotSealTable,
    depot_order: &DepotWorkOrder,
    depot_entry: &DepotWorkEntry,
    depot_key: &str,
    depot_registry: &BTreeSet<String>,
    depot_presence: bool,
) -> DepotRowState {
    if depot_registry.contains(depot_key)
        || depot_seal_check(
            depot_seals,
            depot_order.depot_order_seal,
            depot_order.depot_order_origin,
            depot_entry,
            depot_key,
        )
    {
        DepotRowState::DepotRowSeal
    } else if !depot_presence {
        DepotRowState::DepotRowAbsence
    } else {
        DepotRowState::DepotRowAcceptance
    }
}

pub(super) fn depot_exclusions_read<'paths>(
    depot_snapshot: &'paths DepotStoredSnapshot,
    depot_entries: &'paths [DepotWorkEntry],
) -> (Vec<&'paths str>, Vec<&'paths str>) {
    let mut depot_output = Vec::new();
    let mut depot_paths = Vec::new();
    for depot_entry in &depot_snapshot.depot_list {
        if !matches!(
            depot_entry.depot_item.wharf_run_state.wharf_state,
            WharfState::WharfPendingState | WharfState::WharfStateRunning
        ) {
            continue;
        }
        let depot_item = &depot_entry.depot_item;
        if !depot_item.wharf_output_path.is_empty() {
            depot_output.push(depot_item.wharf_output_path.as_str());
        }
        if !depot_item.wharf_source.is_empty() {
            depot_paths.push(depot_item.wharf_source.as_str());
        }
        for depot_source in &depot_item.wharf_merge_sources {
            if !depot_source.is_empty() {
                depot_paths.push(depot_source.as_str());
            }
        }
    }
    for depot_entry in depot_entries {
        let depot_combination = depot_entry.depot_entry_group.is_some()
            || depot_entry
                .depot_entry_order
                .as_ref()
                .is_some_and(|wharf_order| {
                    wharf_order.wharf_item_kind == WharfKind::WharfKindCombination
                });
        if depot_combination && !depot_entry.depot_entry_path.is_empty() {
            depot_paths.push(depot_entry.depot_entry_path.as_str());
        }
    }
    (depot_output, depot_paths)
}

pub(super) fn depot_proposal_record(
    depot_result: Result<WharfItemResult, String>,
    (depot_metadata, depot_entirety, depot_members): (DepotMetadata, bool, &[usize]),
    (depot_registry, depot_proposals, depot_rows, depot_ending): (
        &mut BTreeSet<String>,
        &mut Vec<(WharfItem, DepotMetadata)>,
        &mut Vec<DepotWorkRow>,
        &mut DepotWorkEnding,
    ),
) {
    match depot_result {
        Ok(wharf_result) => {
            if let Some(depot_key) = wharf_result
                .wharf_result_key
                .filter(|depot_value| !depot_value.is_empty())
            {
                depot_registry.insert(depot_key);
            }
            depot_proposals.push((wharf_result.wharf_result_item, depot_metadata));
        }
        Err(depot_reason) => {
            if depot_entirety {
                *depot_ending = DepotWorkEnding::DepotEndingFailure(DepotFailure::DepotRefusal);
            }
            depot_rows_update(depot_rows, depot_members, depot_reason);
        }
    }
}

pub(super) fn depot_cancel_check(
    depot_flag: &core::sync::atomic::AtomicBool,
    depot_ending: &mut DepotWorkEnding,
) -> bool {
    if *depot_ending == DepotWorkEnding::DepotEndingCompletion
        && depot_flag.load(core::sync::atomic::Ordering::Acquire)
    {
        *depot_ending = DepotWorkEnding::DepotEndingCancellation;
    }
    *depot_ending != DepotWorkEnding::DepotEndingCompletion
}

pub(super) fn depot_rows_update(
    depot_rows: &mut [DepotWorkRow],
    depot_members: &[usize],
    depot_reason: String,
) {
    for &depot_index in depot_members {
        if let Some(depot_row) = depot_rows.get_mut(depot_index) {
            depot_row.depot_row_state = DepotRowState::DepotRowDestination(depot_reason.clone());
        }
    }
}
