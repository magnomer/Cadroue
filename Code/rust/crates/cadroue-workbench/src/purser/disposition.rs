use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec,
    vec::Vec,
};

use cadroue_application::depot::contract::{
    DepotStoredEntry, DepotStoredFact, DepotStoredRelay, DepotStoredSnapshot, DepotStoredTarget,
};
use cadroue_application::purser::contract::{PurserRelayEntry, PurserRelayStatus};
use cadroue_application::wharf::contract::WharfState;

use crate::sortie::contract::{SORTIE_FINISH_TARGET, SortieChain, SortieRelayItem};

use super::relay::{purser_chain_find, purser_origin_resolve};

pub(super) fn purser_entries_build(purser_snapshot: &DepotStoredSnapshot) -> Vec<PurserRelayEntry> {
    purser_snapshot
        .depot_list
        .iter()
        .map(purser_entry_convert)
        .collect()
}

pub(super) fn purser_items_build(
    purser_entries: Vec<PurserRelayEntry>,
    purser_status: Vec<PurserRelayStatus>,
    purser_snapshot: &DepotStoredSnapshot,
    purser_running: &BTreeSet<[u8; 16]>,
) -> Vec<SortieRelayItem> {
    purser_entries
        .into_iter()
        .zip(purser_status)
        .zip(&purser_snapshot.depot_list)
        .map(
            |((purser_entry, purser_status), depot_entry)| SortieRelayItem {
                sortie_relay_work: purser_entry.purser_relay_work,
                sortie_relay_batch: purser_entry.purser_relay_batch,
                sortie_relay_tab: purser_entry.purser_relay_tab,
                sortie_relay_target: purser_entry.purser_relay_target,
                sortie_relay_pid: purser_entry.purser_relay_pid,
                sortie_relay_stamp: purser_entry.purser_relay_stamp,
                sortie_relay_absence: purser_status.purser_status_absence,
                sortie_relay_source: purser_entry.purser_relay_source,
                sortie_relay_output: purser_entry.purser_relay_output,
                sortie_relay_existence: purser_status.purser_status_existence,
                sortie_relay_completion: purser_entry.purser_relay_completion,
                sortie_relay_ending: purser_entry.purser_relay_ending
                    && (purser_entry.purser_relay_completion
                        || !purser_running.contains(&purser_entry.purser_relay_work)),
                sortie_relay_combination: !depot_entry.depot_item.wharf_merge_sources.is_empty(),
            },
        )
        .collect()
}

fn purser_entry_convert(depot_entry: &DepotStoredEntry) -> PurserRelayEntry {
    let depot_item = &depot_entry.depot_item;
    let depot_relay = match depot_entry.depot_metadata.depot_relay {
        DepotStoredFact::DepotValue(depot_relay) => Some(depot_relay),
        _ => None,
    };
    let purser_tab = match depot_relay {
        Some(depot_relay) if depot_relay.depot_identity != [0; 16] => depot_relay.depot_identity,
        _ => match depot_entry.depot_metadata.depot_stage {
            DepotStoredFact::DepotValue(depot_stage) if depot_stage != [0; 16] => depot_stage,
            _ => match depot_entry.depot_metadata.depot_tab {
                DepotStoredFact::DepotValue(depot_tab) => depot_tab,
                _ => [0; 16],
            },
        },
    };
    let (purser_target, purser_pid, purser_stamp) = match depot_relay {
        Some(DepotStoredRelay {
            depot_target,
            depot_process,
            depot_stamp,
            ..
        }) => (
            match depot_target {
                DepotStoredTarget::DepotTargetAbsence => [0; 16],
                DepotStoredTarget::DepotTargetEnding => SORTIE_FINISH_TARGET,
                DepotStoredTarget::DepotTargetTab(depot_tab) => depot_tab,
            },
            match depot_process {
                DepotStoredFact::DepotValue(depot_process) => depot_process,
                _ => 0,
            },
            match depot_stamp {
                DepotStoredFact::DepotValue(depot_stamp) => depot_stamp,
                _ => 0,
            },
        ),
        None => ([0; 16], 0, 0),
    };
    let purser_state = depot_item.wharf_run_state.wharf_state;
    let purser_completion = purser_state == WharfState::WharfStateCompletion;
    let purser_ending = matches!(
        purser_state,
        WharfState::WharfStateCompletion
            | WharfState::WharfPartialState
            | WharfState::WharfStateFailure
            | WharfState::WharfStateBlockage
            | WharfState::WharfStateCancellation
    );
    PurserRelayEntry {
        purser_relay_work: depot_item.wharf_identity,
        purser_relay_batch: depot_item.wharf_batch,
        purser_relay_tab: purser_tab,
        purser_relay_target: purser_target,
        purser_relay_pid: purser_pid,
        purser_relay_stamp: purser_stamp,
        purser_relay_source: purser_sources_read(depot_entry),
        purser_relay_output: depot_item.wharf_output_path.clone(),
        purser_relay_completion: purser_completion,
        purser_relay_ending: purser_ending,
    }
}

fn purser_sources_read(depot_entry: &DepotStoredEntry) -> Vec<String> {
    let depot_item = &depot_entry.depot_item;
    if !depot_item.wharf_merge_sources.is_empty() {
        depot_item.wharf_merge_sources.clone()
    } else if !depot_item.wharf_source.is_empty() {
        vec![depot_item.wharf_source.clone()]
    } else {
        Vec::new()
    }
}

pub(super) fn purser_drain_read(
    purser_sources: &[([u8; 16], Vec<String>, bool)],
) -> Vec<([u8; 16], Vec<String>)> {
    purser_sources
        .iter()
        .map(|(purser_tab, purser_paths, _)| (*purser_tab, purser_paths.clone()))
        .collect()
}

pub(super) fn purser_origin_read(
    purser_item: &SortieRelayItem,
    purser_chains: &BTreeMap<[u8; 16], Option<SortieChain>>,
) -> [u8; 16] {
    purser_origin_resolve(
        purser_chain_find(purser_chains, purser_item.sortie_relay_batch),
        purser_item.sortie_relay_tab,
    )
}

pub(super) fn purser_provenance_read(
    purser_items: &[SortieRelayItem],
    purser_state: &mut crate::lading::contract::LadingRelayState,
    purser_keys: &BTreeMap<String, String>,
    purser_origin_map: &BTreeMap<[u8; 16], BTreeMap<String, [u8; 16]>>,
    purser_chains: &BTreeMap<[u8; 16], Option<SortieChain>>,
) {
    for purser_item in purser_items {
        let purser_work = purser_item.sortie_relay_work;
        if !purser_item.sortie_relay_ending {
            purser_state.lading_relay_discharge.remove(&purser_work);
        }
        if !purser_item.sortie_relay_combination
            || purser_state.lading_relay_discharge.contains(&purser_work)
        {
            continue;
        }
        let purser_origin = purser_origin_read(purser_item, purser_chains);
        purser_state
            .lading_relay_provenance
            .entry(purser_work)
            .or_insert_with(|| {
                purser_item
                    .sortie_relay_source
                    .iter()
                    .map(|purser_path| {
                        purser_origin_map
                            .get(&purser_origin)?
                            .get(purser_keys.get(purser_path)?)
                            .copied()
                    })
                    .collect()
            });
    }
}

pub(super) fn purser_disposition_read(
    purser_items: &[SortieRelayItem],
    purser_state: &mut crate::lading::contract::LadingRelayState,
    purser_keys: &BTreeMap<String, String>,
    purser_chains: &BTreeMap<[u8; 16], Option<SortieChain>>,
    purser_faults: &BTreeSet<[u8; 16]>,
    purser_origin_map: &BTreeMap<[u8; 16], BTreeMap<String, [u8; 16]>>,
    purser_sources: &mut Vec<([u8; 16], Vec<String>, bool)>,
    purser_emptying: bool,
) -> Vec<([u8; 16], Vec<String>, [u8; 16])> {
    let mut purser_tab_map = BTreeMap::new();
    let mut purser_batch_map = BTreeMap::new();
    let mut purser_candidates = Vec::new();
    for purser_item in purser_items {
        let purser_work = purser_item.sortie_relay_work;
        let purser_origin = purser_origin_read(purser_item, purser_chains);
        let purser_receipt = purser_state.lading_relay_receipt.contains(&purser_work);
        let purser_pending_flag = !purser_item.sortie_relay_ending
            || purser_faults.contains(&purser_item.sortie_relay_batch)
            || (purser_item.sortie_relay_completion
                && purser_item.sortie_relay_target != [0; 16]
                && !purser_receipt
                && !purser_state.lading_relay_omission.contains(&purser_work));
        if !purser_pending_flag && purser_state.lading_relay_discharge.insert(purser_work) {
            purser_candidates.push((purser_item, purser_origin, purser_receipt));
        }
        if !purser_pending_flag && purser_item.sortie_relay_completion {
            continue;
        }
        for purser_path in &purser_item.sortie_relay_source {
            let Some(purser_key) = purser_keys.get(purser_path) else {
                continue;
            };
            if purser_origin != [0; 16] {
                *purser_tab_map
                    .entry((purser_origin, purser_key))
                    .or_insert(false) |= purser_pending_flag;
            }
            *purser_batch_map
                .entry((purser_item.sortie_relay_batch, purser_key))
                .or_insert(false) |= purser_pending_flag;
        }
    }
    let mut purser_discharge_map = BTreeMap::new();
    let mut purser_source_table = BTreeMap::new();
    for (purser_item, purser_origin, purser_receipt) in purser_candidates {
        let purser_provenance = purser_state
            .lading_relay_provenance
            .remove(&purser_item.sortie_relay_work);
        let Some(purser_table) = purser_origin_map.get(&purser_origin) else {
            continue;
        };
        let purser_notice = purser_item.sortie_relay_target != SORTIE_FINISH_TARGET;
        for (purser_position, purser_path) in purser_item.sortie_relay_source.iter().enumerate() {
            let Some(purser_key) = purser_keys.get(purser_path) else {
                continue;
            };
            let purser_batch = purser_item.sortie_relay_batch;
            let purser_member_batch = match &purser_provenance {
                Some(purser_members) => purser_members.get(purser_position).copied().flatten(),
                None => Some(purser_batch),
            };
            let Some(purser_member_batch) = purser_member_batch
                .filter(|purser_member| purser_table.get(purser_key) == Some(purser_member))
            else {
                continue;
            };
            let purser_guard = purser_tab_map.get(&(purser_origin, purser_key));
            let purser_sibling = purser_batch_map.get(&(purser_batch, purser_key));
            if purser_guard == Some(&true) || purser_sibling == Some(&true) {
                continue;
            }
            if purser_receipt
                && (purser_emptying || !purser_notice)
                && purser_guard.is_none()
                && purser_sibling.is_none()
            {
                purser_source_table
                    .entry((purser_origin, purser_notice))
                    .or_insert_with(Vec::new)
                    .push(purser_path.clone());
            } else {
                purser_discharge_map
                    .entry((purser_origin, purser_member_batch))
                    .or_insert_with(Vec::new)
                    .push(purser_path.clone());
            }
        }
    }
    purser_sources.extend(purser_source_table.into_iter().map(
        |((purser_origin, purser_notice), purser_paths)| {
            (purser_origin, purser_paths, purser_notice)
        },
    ));
    purser_discharge_map
        .into_iter()
        .map(|((purser_tab, purser_batch), purser_paths)| (purser_tab, purser_paths, purser_batch))
        .collect()
}

pub(super) fn purser_cycle_check(
    lading_state: &mut crate::lading::contract::LadingRelayState,
    purser_item: &SortieRelayItem,
    purser_keys: &BTreeMap<String, String>,
) -> bool {
    let purser_batch = purser_item.sortie_relay_batch;
    let mut purser_trail = BTreeSet::from([purser_item.sortie_relay_tab]);
    for purser_path in &purser_item.sortie_relay_source {
        if let Some(purser_key) = purser_keys.get(purser_path)
            && let Some(purser_parent) = lading_state
                .lading_relay_trail
                .get(&(purser_batch, purser_key.clone()))
        {
            purser_trail.extend(purser_parent);
        }
    }
    if purser_trail.contains(&purser_item.sortie_relay_target) {
        return true;
    }
    if let Some(purser_output) = purser_keys.get(&purser_item.sortie_relay_output) {
        lading_state
            .lading_relay_trail
            .insert((purser_batch, purser_output.clone()), purser_trail);
    }
    false
}
