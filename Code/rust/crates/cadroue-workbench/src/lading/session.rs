use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec,
    vec::Vec,
};

use cadroue_application::depot::contract::DepotSealTable;

use crate::lading::LadingRack;
use crate::lading::contract::{
    LadingEntry, LadingReading, LadingRelayRefusal, LadingSelection, LadingSnapshot,
};

#[derive(Clone, Debug, Eq, PartialEq)]
struct LadingRow {
    lading_entry_number: u64,
    lading_entry_path: String,
    lading_entry_key: String,
    lading_entry_batch: [u8; 16],
    lading_entry_delivery: bool,
}

#[derive(Default)]
pub(super) struct LadingSession {
    lading_entries: Vec<LadingRow>,
    lading_last_number: u64,
    lading_pending_number: Option<u64>,
    lading_selection: Vec<u64>,
    lading_preview: Option<String>,
    lading_preview_key: Option<String>,
}

pub(super) fn lading_origin_read(lading_session: &LadingSession) -> BTreeMap<String, [u8; 16]> {
    lading_session
        .lading_entries
        .iter()
        .map(|lading_row| {
            (
                lading_row.lading_entry_key.clone(),
                lading_row.lading_entry_batch,
            )
        })
        .collect()
}

fn lading_seal_check(
    lading_row: &LadingRow,
    lading_tab: [u8; 16],
    lading_seals: &DepotSealTable,
    lading_batch: Option<[u8; 16]>,
) -> bool {
    let lading_key = lading_row.lading_entry_key.as_str();
    (lading_row.lading_entry_batch != [0; 16]
        && lading_batch != Some(lading_row.lading_entry_batch)
        && lading_seals
            .depot_seal_batch
            .contains(&lading_row.lading_entry_batch))
        || lading_seals
            .depot_seal_source
            .get(&lading_tab)
            .is_some_and(|lading_keys| lading_keys.contains(lading_key))
        || lading_seals
            .depot_seal_source
            .get(&[0; 16])
            .is_some_and(|lading_keys| lading_keys.contains(lading_key))
}

fn lading_entries_build(
    lading_session: &LadingSession,
    lading_tab: [u8; 16],
    lading_seals: &DepotSealTable,
) -> Vec<LadingEntry> {
    lading_session
        .lading_entries
        .iter()
        .map(|lading_row| LadingEntry {
            lading_entry_number: lading_row.lading_entry_number,
            lading_entry_path: lading_row.lading_entry_path.clone(),
            lading_entry_batch: lading_row.lading_entry_batch,
            lading_entry_seal: lading_seal_check(lading_row, lading_tab, lading_seals, None),
            lading_entry_delivery: lading_row.lading_entry_delivery,
        })
        .collect()
}

fn lading_reading_build(
    lading_session: &LadingSession,
    lading_tab: [u8; 16],
    lading_seals: &DepotSealTable,
    lading_number: Option<u64>,
    lading_removal: Vec<String>,
) -> LadingReading {
    LadingReading {
        lading_reading_number: lading_number,
        lading_reading_entries: lading_entries_build(lading_session, lading_tab, lading_seals),
        lading_reading_removal: lading_removal,
    }
}

fn lading_row_add(
    lading_session: &mut LadingSession,
    lading_path: String,
    lading_key: String,
    lading_batch: [u8; 16],
    lading_delivery: bool,
) -> u64 {
    let lading_number = lading_session.lading_last_number.saturating_add(1);
    lading_session.lading_last_number = lading_number;
    lading_session.lading_entries.push(LadingRow {
        lading_entry_number: lading_number,
        lading_entry_path: lading_path,
        lading_entry_key: lading_key,
        lading_entry_batch: lading_batch,
        lading_entry_delivery: lading_delivery,
    });
    lading_number
}

pub(super) fn lading_dispatch_read(
    lading_rack: &LadingRack,
    lading_tab: [u8; 16],
) -> (LadingSnapshot, Option<&str>) {
    let lading_seals = DepotSealTable::default();
    lading_rack
        .lading_table
        .get(&lading_tab)
        .map(|lading_session| {
            (
                LadingSnapshot {
                    lading_snapshot_entries: lading_entries_build(
                        lading_session,
                        lading_tab,
                        &lading_seals,
                    ),
                },
                lading_session.lading_preview.as_deref(),
            )
        })
        .unwrap_or_default()
}

pub(super) fn lading_rack_read(
    lading_rack: &LadingRack,
    lading_tab: [u8; 16],
    lading_seals: &DepotSealTable,
) -> Option<LadingReading> {
    let lading_session = lading_rack.lading_table.get(&lading_tab)?;
    Some(lading_reading_build(
        lading_session,
        lading_tab,
        lading_seals,
        lading_session.lading_pending_number,
        Vec::new(),
    ))
}

pub(super) fn lading_pending_clear(lading_rack: &mut LadingRack, lading_tab: [u8; 16]) {
    if let Some(lading_session) = lading_rack.lading_table.get_mut(&lading_tab) {
        lading_session.lading_pending_number = None;
    }
}

pub(super) fn lading_selection_save(
    lading_rack: &mut LadingRack,
    lading_tab: [u8; 16],
    lading_selection: LadingSelection,
    lading_preview_key: Option<String>,
) {
    if let Some(lading_session) = lading_rack.lading_table.get_mut(&lading_tab) {
        lading_session.lading_preview_key = lading_preview_key;
        lading_session.lading_selection = lading_selection.lading_selection;
        lading_session.lading_preview = lading_selection.lading_preview;
    }
}

pub(super) fn lading_rack_insert(
    lading_rack: &mut LadingRack,
    lading_tab: [u8; 16],
    lading_candidates: Vec<(String, String)>,
    lading_batch: [u8; 16],
    lading_seals: &DepotSealTable,
) -> Option<(LadingReading, bool)> {
    let lading_session = lading_rack.lading_table.get_mut(&lading_tab)?;
    let mut lading_keys: BTreeSet<String> = lading_session
        .lading_entries
        .iter()
        .map(|lading_row| lading_row.lading_entry_key.clone())
        .collect();
    let mut lading_addition_flag = false;
    let mut lading_addition = None;
    let mut lading_number = None;
    for (lading_path, lading_key) in lading_candidates {
        if lading_keys.insert(lading_key.clone()) {
            let lading_slot =
                lading_row_add(lading_session, lading_path, lading_key, lading_batch, false);
            if !lading_addition_flag {
                lading_addition_flag = true;
                lading_addition = Some(lading_slot);
            }
        } else if lading_number.is_none() {
            lading_number = lading_session
                .lading_entries
                .iter()
                .find(|lading_row| lading_row.lading_entry_key == lading_key)
                .map(|lading_row| lading_row.lading_entry_number);
        }
    }
    Some((
        lading_reading_build(
            lading_session,
            lading_tab,
            lading_seals,
            lading_addition.or(lading_number),
            Vec::new(),
        ),
        lading_addition_flag,
    ))
}

pub(super) fn lading_removal_apply(
    lading_session: &mut LadingSession,
    lading_tab: [u8; 16],
    lading_numbers: Option<&[u64]>,
    lading_seals: &DepotSealTable,
) -> LadingReading {
    let lading_origin_index = lading_session
        .lading_selection
        .iter()
        .filter_map(|lading_number| {
            lading_session
                .lading_entries
                .iter()
                .position(|lading_row| lading_row.lading_entry_number == *lading_number)
        })
        .min();
    let mut lading_removal = Vec::new();
    lading_session.lading_entries.retain(|lading_row| {
        let lading_seal_flag = lading_seal_check(lading_row, lading_tab, lading_seals, None);
        let lading_target_flag = lading_numbers
            .is_none_or(|lading_list| lading_list.contains(&lading_row.lading_entry_number));
        if lading_target_flag && !lading_seal_flag {
            lading_removal.push(lading_row.lading_entry_path.clone());
            false
        } else {
            true
        }
    });
    lading_successor_select(lading_session, lading_origin_index);
    lading_reading_build(
        lading_session,
        lading_tab,
        lading_seals,
        None,
        lading_removal,
    )
}

fn lading_successor_select(lading_session: &mut LadingSession, lading_origin_index: Option<usize>) {
    lading_session.lading_selection.retain(|lading_number| {
        lading_session
            .lading_entries
            .iter()
            .any(|lading_row| lading_row.lading_entry_number == *lading_number)
    });
    if lading_session.lading_selection.is_empty()
        && let Some(lading_index) = lading_origin_index
        && let Some(lading_successor) = lading_session
            .lading_entries
            .get(lading_index.min(lading_session.lading_entries.len().saturating_sub(1)))
    {
        lading_session.lading_selection = vec![lading_successor.lading_entry_number];
        lading_session.lading_preview = Some(lading_successor.lading_entry_path.clone());
        lading_session.lading_preview_key = Some(lading_successor.lading_entry_key.clone());
        return;
    }
    if let Some(lading_preview_key) = &lading_session.lading_preview_key
        && !lading_session
            .lading_entries
            .iter()
            .any(|lading_row| &lading_row.lading_entry_key == lading_preview_key)
    {
        lading_session.lading_preview = None;
        lading_session.lading_preview_key = None;
    }
}

pub(super) fn lading_delivery_apply(
    lading_rack: &mut LadingRack,
    lading_tab: [u8; 16],
    lading_seals: &DepotSealTable,
    lading_path: String,
    lading_key: String,
    lading_batch: [u8; 16],
) -> Result<bool, LadingRelayRefusal> {
    let lading_session = lading_rack
        .lading_table
        .get_mut(&lading_tab)
        .ok_or(LadingRelayRefusal::LadingRelayAbsence)?;
    if let Some(lading_entry) = lading_session
        .lading_entries
        .iter_mut()
        .find(|lading_row| lading_row.lading_entry_key == lading_key)
    {
        if lading_seal_check(lading_entry, lading_tab, lading_seals, Some(lading_batch)) {
            return Err(LadingRelayRefusal::LadingRelayConflict);
        }
        lading_entry.lading_entry_batch = lading_batch;
        lading_entry.lading_entry_delivery = lading_batch != [0u8; 16];
        return Ok(false);
    }
    lading_row_add(
        lading_session,
        lading_path,
        lading_key,
        lading_batch,
        lading_batch != [0u8; 16],
    );
    Ok(true)
}

pub(super) fn lading_source_remove(
    lading_rack: &mut LadingRack,
    lading_tab: [u8; 16],
    lading_keys: &BTreeSet<String>,
) -> usize {
    let Some(lading_session) = lading_rack.lading_table.get_mut(&lading_tab) else {
        return 0;
    };
    let lading_count = lading_session.lading_entries.len();
    lading_session
        .lading_entries
        .retain(|lading_row| !lading_keys.contains(&lading_row.lading_entry_key));
    let lading_removal = lading_count.saturating_sub(lading_session.lading_entries.len());
    if lading_removal > 0 {
        lading_successor_select(lading_session, None);
    }
    lading_removal
}

pub(super) fn lading_seal_release(
    lading_rack: &mut LadingRack,
    lading_discharge_map: &BTreeMap<[u8; 16], BTreeMap<String, [u8; 16]>>,
    lading_replacement: Option<[u8; 16]>,
) -> usize {
    let Some(lading_value) = lading_replacement.filter(|lading_id| *lading_id != [0u8; 16]) else {
        return 0;
    };
    let mut lading_count = 0;
    for (&lading_key, lading_session) in &mut lading_rack.lading_table {
        let Some(lading_keys) = lading_discharge_map.get(&lading_key) else {
            continue;
        };
        for lading_row in &mut lading_session.lading_entries {
            if lading_keys.get(&lading_row.lading_entry_key) == Some(&lading_row.lading_entry_batch)
            {
                lading_row.lading_entry_batch = lading_value;
                lading_row.lading_entry_delivery = false;
                lading_count += 1;
            }
        }
    }
    lading_count
}

pub(super) fn lading_cohort_read(lading_rack: &LadingRack) -> Vec<([u8; 16], [u8; 16])> {
    let mut lading_cohorts = Vec::new();
    for (&lading_tab, lading_session) in &lading_rack.lading_table {
        let mut lading_batches = BTreeSet::new();
        for lading_row in &lading_session.lading_entries {
            if lading_row.lading_entry_delivery
                && lading_row.lading_entry_batch != [0u8; 16]
                && lading_batches.insert(lading_row.lading_entry_batch)
            {
                lading_cohorts.push((lading_row.lading_entry_batch, lading_tab));
            }
        }
    }
    lading_cohorts
}

pub(super) fn lading_selection_read(
    lading_rack: &LadingRack,
    lading_tab: [u8; 16],
) -> LadingSelection {
    lading_rack
        .lading_table
        .get(&lading_tab)
        .map(|lading_session| LadingSelection {
            lading_selection: lading_session.lading_selection.clone(),
            lading_preview: lading_session.lading_preview.clone(),
        })
        .unwrap_or_default()
}
