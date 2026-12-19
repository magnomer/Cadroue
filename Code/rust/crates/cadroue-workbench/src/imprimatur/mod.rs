pub mod contract;

use alloc::{
    collections::{BTreeSet, VecDeque},
    string::String,
};

use crate::imprimatur::contract::{
    ImprimaturCohort, ImprimaturContract, ImprimaturEdge, ImprimaturItem, ImprimaturReading,
    ImprimaturState,
};

pub struct ImprimaturEntrance;

impl ImprimaturContract for ImprimaturEntrance {
    fn imprimatur_stage_check(
        &self,
        imprimatur_edges: &[ImprimaturEdge],
        imprimatur_items: &[ImprimaturItem],
        imprimatur_receipts: &BTreeSet<[u8; 16]>,
        imprimatur_inputs: &[String],
        imprimatur_batch: [u8; 16],
        imprimatur_stage: [u8; 16],
    ) -> bool {
        !imprimatur_items.iter().any(|imprimatur_item| {
            if imprimatur_item.imprimatur_item_batch != imprimatur_batch
                || (imprimatur_item.imprimatur_item_ending
                    && !imprimatur_item.imprimatur_item_completion)
            {
                return false;
            }
            if imprimatur_item.imprimatur_item_completion
                && (imprimatur_receipts.contains(&imprimatur_item.imprimatur_item_work)
                    || imprimatur_inputs.iter().any(|imprimatur_path| {
                        imprimatur_path
                            .eq_ignore_ascii_case(&imprimatur_item.imprimatur_item_output)
                    }))
            {
                return false;
            }
            imprimatur_reach_check(
                imprimatur_edges,
                imprimatur_item.imprimatur_item_target,
                imprimatur_stage,
            )
        })
    }

    fn imprimatur_cohort_read(
        &self,
        imprimatur_state: &ImprimaturState,
        imprimatur_edges: &[ImprimaturEdge],
        imprimatur_items: &[ImprimaturItem],
        imprimatur_cohorts: &[ImprimaturCohort],
        imprimatur_receipts: &BTreeSet<[u8; 16]>,
    ) -> ImprimaturReading {
        ImprimaturReading {
            imprimatur_reading_cohort: imprimatur_cohorts
                .iter()
                .copied()
                .filter(|&imprimatur_cohort| {
                    imprimatur_cohort_check(
                        imprimatur_state,
                        imprimatur_edges,
                        imprimatur_items,
                        imprimatur_cohorts,
                        imprimatur_receipts,
                        imprimatur_cohort,
                    )
                })
                .collect(),
        }
    }

    fn imprimatur_notice_record(
        &self,
        imprimatur_state: &mut ImprimaturState,
        imprimatur_key: ([u8; 16], [u8; 16]),
        imprimatur_detail: String,
    ) -> bool {
        if imprimatur_state.imprimatur_notice_map.get(&imprimatur_key) == Some(&imprimatur_detail) {
            return false;
        }
        imprimatur_state
            .imprimatur_notice_map
            .insert(imprimatur_key, imprimatur_detail);
        true
    }

    fn imprimatur_fire_record(
        &self,
        imprimatur_state: &mut ImprimaturState,
        imprimatur_batch: [u8; 16],
        imprimatur_tab: [u8; 16],
    ) -> bool {
        imprimatur_state
            .imprimatur_notice_map
            .remove(&(imprimatur_batch, imprimatur_tab));
        imprimatur_state
            .imprimatur_fire_table
            .insert((imprimatur_batch, imprimatur_tab))
    }

    fn imprimatur_pending_add(
        &self,
        imprimatur_state: &mut ImprimaturState,
        imprimatur_batch: [u8; 16],
    ) -> usize {
        let imprimatur_entry = imprimatur_state
            .imprimatur_pending_map
            .entry(imprimatur_batch)
            .or_insert(0);
        *imprimatur_entry += 1;
        *imprimatur_entry
    }

    fn imprimatur_pending_remove(
        &self,
        imprimatur_state: &mut ImprimaturState,
        imprimatur_batch: [u8; 16],
    ) -> usize {
        let Some(imprimatur_entry) = imprimatur_state
            .imprimatur_pending_map
            .get_mut(&imprimatur_batch)
        else {
            return 0;
        };
        if *imprimatur_entry <= 1 {
            imprimatur_state
                .imprimatur_pending_map
                .remove(&imprimatur_batch);
            0
        } else {
            *imprimatur_entry -= 1;
            *imprimatur_entry
        }
    }

    fn imprimatur_state_clear(
        &self,
        imprimatur_state: &mut ImprimaturState,
        imprimatur_batches: &BTreeSet<[u8; 16]>,
    ) -> usize {
        imprimatur_state
            .imprimatur_notice_map
            .retain(|(imprimatur_batch, _), _| imprimatur_batches.contains(imprimatur_batch));
        let imprimatur_count = imprimatur_state.imprimatur_fire_table.len()
            + imprimatur_state.imprimatur_pending_map.len();
        imprimatur_state
            .imprimatur_fire_table
            .retain(|(imprimatur_batch, _)| imprimatur_batches.contains(imprimatur_batch));
        imprimatur_state
            .imprimatur_pending_map
            .retain(|imprimatur_batch, _| imprimatur_batches.contains(imprimatur_batch));
        let imprimatur_remainder = imprimatur_state.imprimatur_fire_table.len()
            + imprimatur_state.imprimatur_pending_map.len();
        imprimatur_count.saturating_sub(imprimatur_remainder)
    }
}

fn imprimatur_reach_check(
    imprimatur_edges: &[ImprimaturEdge],
    imprimatur_source: [u8; 16],
    imprimatur_target: [u8; 16],
) -> bool {
    if imprimatur_source == [0; 16] || imprimatur_target == [0; 16] {
        return false;
    }
    if imprimatur_source == imprimatur_target {
        return true;
    }
    let mut imprimatur_table = BTreeSet::new();
    let mut imprimatur_queue = VecDeque::new();
    imprimatur_table.insert(imprimatur_source);
    imprimatur_queue.push_back(imprimatur_source);
    while let Some(imprimatur_current) = imprimatur_queue.pop_front() {
        for imprimatur_edge in imprimatur_edges {
            if imprimatur_edge.imprimatur_edge_source != imprimatur_current
                || imprimatur_edge.imprimatur_edge_target == [0; 16]
            {
                continue;
            }
            if imprimatur_edge.imprimatur_edge_target == imprimatur_target {
                return true;
            }
            if imprimatur_table.insert(imprimatur_edge.imprimatur_edge_target) {
                imprimatur_queue.push_back(imprimatur_edge.imprimatur_edge_target);
            }
        }
    }
    false
}

fn imprimatur_cohort_check(
    imprimatur_state: &ImprimaturState,
    imprimatur_edges: &[ImprimaturEdge],
    imprimatur_items: &[ImprimaturItem],
    imprimatur_cohorts: &[ImprimaturCohort],
    imprimatur_receipts: &BTreeSet<[u8; 16]>,
    imprimatur_cohort: ImprimaturCohort,
) -> bool {
    let imprimatur_batch = imprimatur_cohort.imprimatur_cohort_batch;
    let imprimatur_tab = imprimatur_cohort.imprimatur_cohort_tab;
    if imprimatur_state
        .imprimatur_fire_table
        .contains(&(imprimatur_batch, imprimatur_tab))
        || imprimatur_state
            .imprimatur_pending_map
            .get(&imprimatur_batch)
            .copied()
            .unwrap_or(0)
            > 0
    {
        return false;
    }
    let imprimatur_blocked_item = imprimatur_items.iter().any(|imprimatur_item| {
        imprimatur_item.imprimatur_item_batch == imprimatur_batch
            && (!imprimatur_item.imprimatur_item_ending
                || (imprimatur_item.imprimatur_item_completion
                    && imprimatur_item.imprimatur_item_owner
                    && !imprimatur_receipts.contains(&imprimatur_item.imprimatur_item_work)))
            && imprimatur_reach_check(
                imprimatur_edges,
                imprimatur_item.imprimatur_item_target,
                imprimatur_tab,
            )
    });
    if imprimatur_blocked_item {
        return false;
    }
    !imprimatur_cohorts.iter().any(|imprimatur_peer| {
        imprimatur_peer.imprimatur_cohort_producer
            && imprimatur_peer.imprimatur_cohort_batch == imprimatur_batch
            && imprimatur_peer.imprimatur_cohort_tab != imprimatur_tab
            && !imprimatur_state
                .imprimatur_fire_table
                .contains(&(imprimatur_batch, imprimatur_peer.imprimatur_cohort_tab))
            && imprimatur_reach_check(
                imprimatur_edges,
                imprimatur_peer.imprimatur_cohort_tab,
                imprimatur_tab,
            )
            && (imprimatur_peer.imprimatur_cohort_tab < imprimatur_tab
                || !imprimatur_reach_check(
                    imprimatur_edges,
                    imprimatur_tab,
                    imprimatur_peer.imprimatur_cohort_tab,
                ))
    })
}
