use alloc::vec::Vec;

use crate::nomenclator::contract::NomenclatorPathPort;
use crate::waybill::contract::{WaybillItem, WaybillMoment};

#[derive(Clone, Debug, PartialEq)]
pub struct HeadcountEntry {
    pub headcount_item: WaybillItem,
    pub headcount_lineage: [u8; 16],
    pub headcount_output_key: Option<[u8; 16]>,
    pub headcount_source_key: Option<[u8; 16]>,
    pub headcount_merge_keys: Vec<Option<[u8; 16]>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeadcountLink {
    pub headcount_identity: [u8; 16],
    pub headcount_stage: bool,
    pub headcount_subject: bool,
    pub headcount_ratio: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeadcountFile {
    pub headcount_lineage: [u8; 16],
    pub headcount_subject: bool,
    pub headcount_links: Vec<HeadcountLink>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeadcountSummary {
    pub headcount_input_number: usize,
    pub headcount_opening: Option<WaybillMoment>,
    pub headcount_source_total: Option<i64>,
    pub headcount_output_total: Option<i64>,
    pub headcount_completion_number: usize,
    pub headcount_completion: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeadcountCard {
    pub headcount_batch: [u8; 16],
    pub headcount_files: Vec<HeadcountFile>,
    pub headcount_summary: HeadcountSummary,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeadcountMeter {
    pub headcount_span: Option<i64>,
    pub headcount_speed: Option<f64>,
    pub headcount_ratio: Option<f64>,
}

pub trait HeadcountContract {
    fn headcount_read(headcount_entries: &[HeadcountEntry]) -> Vec<HeadcountCard>;

    fn headcount_items_read(
        headcount_items: &[WaybillItem],
        nomenclator_path_port: &dyn NomenclatorPathPort,
    ) -> Vec<HeadcountCard>;

    fn headcount_item_read(
        headcount_item: &WaybillItem,
        headcount_moment: WaybillMoment,
    ) -> HeadcountMeter;

    fn headcount_batch_read(
        headcount_card: &HeadcountCard,
        headcount_items: &[WaybillItem],
        headcount_moment: WaybillMoment,
    ) -> HeadcountMeter;

    fn headcount_length_read(headcount_item: &WaybillItem, headcount_merge_seconds: f64) -> f64;
}
