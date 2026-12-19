use alloc::{
    collections::{BTreeMap, BTreeSet, btree_map::Entry},
    vec,
    vec::Vec,
};

use super::{headcount_ratio_read, headcount_size_read};
use crate::headcount::contract::{
    HeadcountCard, HeadcountEntry, HeadcountFile, HeadcountLink, HeadcountSummary,
};
use crate::waybill::contract::{WaybillKind, WaybillState};

pub(super) fn headcount_card_read(
    mut headcount_sequence: Vec<(i128, &HeadcountEntry)>,
) -> Vec<HeadcountCard> {
    headcount_sequence.sort_by_key(|(headcount_instant, _)| *headcount_instant);
    let headcount_entries = headcount_sequence
        .into_iter()
        .map(|(_, headcount_entry)| headcount_entry);
    headcount_group_read(headcount_entries, |headcount_entry| {
        headcount_entry.headcount_item.waybill_batch
    })
    .into_iter()
    .map(|(headcount_batch, headcount_members)| {
        headcount_card_build(headcount_batch, &headcount_members)
    })
    .collect()
}

fn headcount_card_build(
    headcount_batch: [u8; 16],
    headcount_members: &[&HeadcountEntry],
) -> HeadcountCard {
    let (headcount_summary, headcount_stages) = headcount_summary_read(headcount_members);
    let headcount_lineages = headcount_chain_read(headcount_members);
    let headcount_files = headcount_lineages
        .iter()
        .filter_map(|(headcount_lineage, headcount_chain)| {
            let headcount_lead = headcount_chain.first()?;
            Some(headcount_file_read(
                *headcount_lineage,
                (headcount_lead, headcount_chain),
                headcount_members,
                &headcount_stages,
            ))
        })
        .collect();
    HeadcountCard {
        headcount_batch,
        headcount_files,
        headcount_summary,
    }
}

fn headcount_chain_read<'entry>(
    headcount_members: &[&'entry HeadcountEntry],
) -> Vec<([u8; 16], Vec<&'entry HeadcountEntry>)> {
    let mut headcount_parents: BTreeMap<[u8; 16], (WaybillKind, [u8; 16])> = BTreeMap::new();
    headcount_group_read(headcount_members.iter().copied(), |headcount_member| {
        let headcount_item = &headcount_member.headcount_item;
        let headcount_lineage =
            if headcount_item.waybill_kind == WaybillKind::WaybillKindCombination {
                headcount_item.waybill_identity
            } else if let Some(headcount_source_key) = headcount_member.headcount_source_key
                && let Some(&(headcount_parent_kind, headcount_parent_key)) =
                    headcount_parents.get(&headcount_source_key)
                && headcount_parent_kind != WaybillKind::WaybillKindDivision
            {
                headcount_parent_key
            } else {
                headcount_member.headcount_lineage
            };
        if let Some(headcount_output_key) = headcount_member.headcount_output_key {
            headcount_parents.insert(
                headcount_output_key,
                (headcount_item.waybill_kind, headcount_lineage),
            );
        }
        headcount_lineage
    })
}

fn headcount_file_read(
    headcount_lineage: [u8; 16],
    (headcount_lead, headcount_chain): (&HeadcountEntry, &[&HeadcountEntry]),
    headcount_members: &[&HeadcountEntry],
    headcount_stages: &BTreeSet<[u8; 16]>,
) -> HeadcountFile {
    let headcount_output_subject = headcount_lead.headcount_item.waybill_kind
        == WaybillKind::WaybillKindCombination
        || headcount_lead.headcount_source_key.is_none();
    let headcount_key = if headcount_output_subject {
        headcount_lead.headcount_output_key
    } else {
        headcount_lead.headcount_source_key
    };
    let headcount_origin = headcount_origin_read(headcount_members, headcount_key);
    let headcount_links = headcount_chain
        .iter()
        .map(|headcount_entry| {
            let headcount_item = &headcount_entry.headcount_item;
            let headcount_source_bytes = headcount_size_read(headcount_item);
            let headcount_subject =
                headcount_key_check(headcount_entry.headcount_output_key, headcount_key);
            let headcount_base = if headcount_subject {
                headcount_source_bytes
            } else {
                headcount_origin
            };
            HeadcountLink {
                headcount_identity: headcount_item.waybill_identity,
                headcount_stage: headcount_stages.contains(&headcount_item.waybill_identity),
                headcount_subject,
                headcount_ratio: headcount_ratio_read(
                    headcount_item.waybill_run_state.waybill_run_bytes,
                    headcount_base,
                ),
            }
        })
        .collect();
    HeadcountFile {
        headcount_lineage,
        headcount_subject: headcount_output_subject,
        headcount_links,
    }
}

fn headcount_origin_read(
    headcount_members: &[&HeadcountEntry],
    headcount_key: Option<[u8; 16]>,
) -> Option<i64> {
    headcount_members.iter().find_map(|headcount_member| {
        let headcount_item = &headcount_member.headcount_item;
        if headcount_key_check(headcount_member.headcount_output_key, headcount_key)
            && headcount_item.waybill_run_state.waybill_run_bytes.is_some()
        {
            return headcount_item.waybill_run_state.waybill_run_bytes;
        }
        headcount_key_check(headcount_member.headcount_source_key, headcount_key)
            .then_some(headcount_item.waybill_source_bytes)
            .flatten()
    })
}

fn headcount_group_read<'entry>(
    headcount_entries: impl IntoIterator<Item = &'entry HeadcountEntry>,
    mut headcount_selector: impl FnMut(&HeadcountEntry) -> [u8; 16],
) -> Vec<([u8; 16], Vec<&'entry HeadcountEntry>)> {
    let mut headcount_positions: BTreeMap<[u8; 16], usize> = BTreeMap::new();
    let mut headcount_groups: Vec<([u8; 16], Vec<&'entry HeadcountEntry>)> = Vec::new();
    for headcount_entry in headcount_entries {
        let headcount_key = headcount_selector(headcount_entry);
        match headcount_positions.entry(headcount_key) {
            Entry::Occupied(headcount_slot) => {
                if let Some((_, headcount_members)) =
                    headcount_groups.get_mut(*headcount_slot.get())
                {
                    headcount_members.push(headcount_entry);
                }
            }
            Entry::Vacant(headcount_slot) => {
                headcount_slot.insert(headcount_groups.len());
                headcount_groups.push((headcount_key, vec![headcount_entry]));
            }
        }
    }
    headcount_groups
}

fn headcount_key_check(
    headcount_candidate: Option<[u8; 16]>,
    headcount_key: Option<[u8; 16]>,
) -> bool {
    matches!(
        (headcount_candidate, headcount_key),
        (Some(headcount_candidate), Some(headcount_key)) if headcount_candidate == headcount_key
    )
}

fn headcount_summary_read(
    headcount_members: &[&HeadcountEntry],
) -> (HeadcountSummary, BTreeSet<[u8; 16]>) {
    let headcount_inputs: Vec<Vec<(Option<[u8; 16]>, Option<i64>)>> = headcount_members
        .iter()
        .map(|headcount_member| headcount_input_read(headcount_member))
        .collect();
    let headcount_consumption: BTreeSet<[u8; 16]> = headcount_inputs
        .iter()
        .flatten()
        .filter_map(|(headcount_key, _)| *headcount_key)
        .collect();
    let headcount_production: BTreeSet<[u8; 16]> = headcount_members
        .iter()
        .filter_map(|headcount_member| headcount_member.headcount_output_key)
        .collect();
    let headcount_stages = headcount_members
        .iter()
        .zip(&headcount_inputs)
        .filter(|(headcount_member, headcount_edges)| {
            headcount_member
                .headcount_output_key
                .is_some_and(|headcount_key| headcount_consumption.contains(&headcount_key))
                && headcount_edges.iter().any(|(headcount_key, _)| {
                    headcount_key
                        .is_some_and(|headcount_key| headcount_production.contains(&headcount_key))
                })
        })
        .map(|(headcount_member, _)| headcount_member.headcount_item.waybill_identity)
        .collect();
    let headcount_source_total = headcount_source_read(&headcount_inputs, &headcount_production);
    let (headcount_output_total, headcount_completion_number) =
        headcount_output_read(headcount_members, &headcount_consumption);
    let headcount_summary = HeadcountSummary {
        headcount_input_number: headcount_consumption
            .difference(&headcount_production)
            .count(),
        headcount_opening: headcount_members
            .first()
            .map(|headcount_member| headcount_member.headcount_item.waybill_time),
        headcount_source_total,
        headcount_output_total,
        headcount_completion_number,
        headcount_completion: headcount_members.iter().all(|headcount_member| {
            !matches!(
                headcount_member
                    .headcount_item
                    .waybill_run_state
                    .waybill_state,
                WaybillState::WaybillPendingState | WaybillState::WaybillStateRunning
            )
        }),
    };
    (headcount_summary, headcount_stages)
}

fn headcount_input_read(headcount_member: &HeadcountEntry) -> Vec<(Option<[u8; 16]>, Option<i64>)> {
    let headcount_item = &headcount_member.headcount_item;
    if headcount_item.waybill_kind != WaybillKind::WaybillKindCombination {
        return vec![(
            headcount_member.headcount_source_key,
            headcount_item.waybill_source_bytes,
        )];
    }
    (0..headcount_item.waybill_merge_sources.len())
        .map(|headcount_position| {
            (
                headcount_member
                    .headcount_merge_keys
                    .get(headcount_position)
                    .copied()
                    .flatten(),
                headcount_item
                    .waybill_merge_bytes
                    .get(headcount_position)
                    .copied()
                    .filter(|&headcount_bytes| headcount_bytes > 0),
            )
        })
        .collect()
}

fn headcount_source_read(
    headcount_inputs: &[Vec<(Option<[u8; 16]>, Option<i64>)>],
    headcount_production: &BTreeSet<[u8; 16]>,
) -> Option<i64> {
    let mut headcount_tally: BTreeSet<[u8; 16]> = BTreeSet::new();
    let mut headcount_total: Option<i64> = None;
    for &(headcount_key, headcount_bytes) in headcount_inputs.iter().flatten() {
        if let Some(headcount_key) = headcount_key
            && !headcount_production.contains(&headcount_key)
            && headcount_tally.insert(headcount_key)
        {
            headcount_total = Some(headcount_total.unwrap_or(0).checked_add(headcount_bytes?)?);
        }
    }
    headcount_total
}

fn headcount_output_read(
    headcount_members: &[&HeadcountEntry],
    headcount_consumption: &BTreeSet<[u8; 16]>,
) -> (Option<i64>, usize) {
    let mut headcount_finality: BTreeSet<[u8; 16]> = BTreeSet::new();
    let mut headcount_total: Option<i64> = None;
    let mut headcount_overflow = false;
    for headcount_member in headcount_members {
        let Some(headcount_key) = headcount_member.headcount_output_key else {
            continue;
        };
        let headcount_state = &headcount_member.headcount_item.waybill_run_state;
        if headcount_consumption.contains(&headcount_key)
            || headcount_state.waybill_state != WaybillState::WaybillStateCompletion
            || !headcount_finality.insert(headcount_key)
        {
            continue;
        }
        if !headcount_overflow && let Some(headcount_bytes) = headcount_state.waybill_run_bytes {
            match headcount_total.unwrap_or(0).checked_add(headcount_bytes) {
                Some(headcount_sum) => headcount_total = Some(headcount_sum),
                None => {
                    headcount_total = None;
                    headcount_overflow = true;
                }
            }
        }
    }
    (headcount_total, headcount_finality.len())
}
