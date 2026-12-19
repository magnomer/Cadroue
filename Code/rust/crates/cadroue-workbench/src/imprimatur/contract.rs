use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ImprimaturEdge {
    pub imprimatur_edge_source: [u8; 16],
    pub imprimatur_edge_target: [u8; 16],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImprimaturItem {
    pub imprimatur_item_work: [u8; 16],
    pub imprimatur_item_batch: [u8; 16],
    pub imprimatur_item_target: [u8; 16],
    pub imprimatur_item_output: String,
    pub imprimatur_item_completion: bool,
    pub imprimatur_item_ending: bool,
    pub imprimatur_item_owner: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ImprimaturCohort {
    pub imprimatur_cohort_batch: [u8; 16],
    pub imprimatur_cohort_tab: [u8; 16],
    pub imprimatur_cohort_producer: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ImprimaturState {
    pub imprimatur_pending_map: BTreeMap<[u8; 16], usize>,
    pub(super) imprimatur_notice_map: BTreeMap<([u8; 16], [u8; 16]), String>,
    pub imprimatur_fire_table: BTreeSet<([u8; 16], [u8; 16])>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ImprimaturReading {
    pub imprimatur_reading_cohort: Vec<ImprimaturCohort>,
}

pub trait ImprimaturContract {
    fn imprimatur_stage_check(
        &self,
        imprimatur_edges: &[ImprimaturEdge],
        imprimatur_items: &[ImprimaturItem],
        imprimatur_receipts: &BTreeSet<[u8; 16]>,
        imprimatur_inputs: &[String],
        imprimatur_batch: [u8; 16],
        imprimatur_stage: [u8; 16],
    ) -> bool;

    fn imprimatur_cohort_read(
        &self,
        imprimatur_state: &ImprimaturState,
        imprimatur_edges: &[ImprimaturEdge],
        imprimatur_items: &[ImprimaturItem],
        imprimatur_cohorts: &[ImprimaturCohort],
        imprimatur_receipts: &BTreeSet<[u8; 16]>,
    ) -> ImprimaturReading;

    fn imprimatur_notice_record(
        &self,
        imprimatur_state: &mut ImprimaturState,
        imprimatur_key: ([u8; 16], [u8; 16]),
        imprimatur_detail: String,
    ) -> bool;

    fn imprimatur_fire_record(
        &self,
        imprimatur_state: &mut ImprimaturState,
        imprimatur_batch: [u8; 16],
        imprimatur_tab: [u8; 16],
    ) -> bool;

    fn imprimatur_pending_add(
        &self,
        imprimatur_state: &mut ImprimaturState,
        imprimatur_batch: [u8; 16],
    ) -> usize;

    fn imprimatur_pending_remove(
        &self,
        imprimatur_state: &mut ImprimaturState,
        imprimatur_batch: [u8; 16],
    ) -> usize;

    fn imprimatur_state_clear(
        &self,
        imprimatur_state: &mut ImprimaturState,
        imprimatur_batches: &BTreeSet<[u8; 16]>,
    ) -> usize;
}
