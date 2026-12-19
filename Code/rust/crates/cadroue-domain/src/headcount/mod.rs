pub mod contract;

use alloc::vec::Vec;

use crate::headcount::contract::{
    HeadcountCard, HeadcountContract, HeadcountEntry, HeadcountMeter,
};
use crate::nomenclator::contract::NomenclatorPathPort;
use crate::waybill::WaybillEntrance;
use crate::waybill::contract::{WAYBILL_TICK_SCALE, WaybillContract, WaybillItem, WaybillMoment};

mod grouping;

const HEADCOUNT_HASH_OFFSET: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
const HEADCOUNT_HASH_FACTOR: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;

pub struct HeadcountEntrance;

impl HeadcountContract for HeadcountEntrance {
    fn headcount_read(headcount_entries: &[HeadcountEntry]) -> Vec<HeadcountCard> {
        let headcount_sequence = headcount_entries
            .iter()
            .map(|headcount_entry| {
                (
                    WaybillEntrance::waybill_instant_read(
                        headcount_entry.headcount_item.waybill_time,
                    ),
                    headcount_entry,
                )
            })
            .collect();
        grouping::headcount_card_read(headcount_sequence)
    }

    fn headcount_items_read(
        headcount_items: &[WaybillItem],
        nomenclator_path_port: &dyn NomenclatorPathPort,
    ) -> Vec<HeadcountCard> {
        let headcount_entries: Vec<HeadcountEntry> = headcount_items
            .iter()
            .map(|headcount_item| headcount_entry_build(nomenclator_path_port, headcount_item))
            .collect();
        Self::headcount_read(&headcount_entries)
    }

    fn headcount_item_read(
        headcount_item: &WaybillItem,
        headcount_moment: WaybillMoment,
    ) -> HeadcountMeter {
        let headcount_span = headcount_span_read(headcount_item, headcount_moment)
            .filter(|&headcount_span| headcount_span > 0);
        let headcount_bytes = headcount_item.waybill_run_state.waybill_run_bytes;
        HeadcountMeter {
            headcount_span,
            headcount_speed: headcount_quotient_read(
                headcount_bytes,
                headcount_span,
                1,
                WAYBILL_TICK_SCALE,
            ),
            headcount_ratio: headcount_ratio_read(
                headcount_bytes,
                headcount_size_read(headcount_item),
            ),
        }
    }

    fn headcount_batch_read(
        headcount_card: &HeadcountCard,
        headcount_items: &[WaybillItem],
        headcount_moment: WaybillMoment,
    ) -> HeadcountMeter {
        let headcount_span = headcount_items
            .iter()
            .filter(|headcount_item| headcount_item.waybill_batch == headcount_card.headcount_batch)
            .filter_map(|headcount_item| headcount_span_read(headcount_item, headcount_moment))
            .try_fold(0i64, i64::checked_add)
            .filter(|&headcount_total| headcount_total > 0);
        let headcount_summary = &headcount_card.headcount_summary;
        HeadcountMeter {
            headcount_span,
            headcount_speed: headcount_quotient_read(
                headcount_summary.headcount_output_total,
                headcount_span,
                1,
                WAYBILL_TICK_SCALE,
            ),
            headcount_ratio: headcount_ratio_read(
                headcount_summary.headcount_output_total,
                headcount_summary.headcount_source_total,
            ),
        }
    }

    fn headcount_length_read(headcount_item: &WaybillItem, headcount_merge_seconds: f64) -> f64 {
        WaybillEntrance::waybill_duration_read(headcount_item, headcount_merge_seconds)
    }
}

pub(super) fn headcount_size_read(headcount_item: &WaybillItem) -> Option<i64> {
    if headcount_item.waybill_merge_sources.len() <= 1 {
        return headcount_item.waybill_source_bytes;
    }
    if headcount_item.waybill_merge_bytes.len() != headcount_item.waybill_merge_sources.len() {
        return None;
    }
    headcount_item
        .waybill_merge_bytes
        .iter()
        .try_fold(0i64, |headcount_total, &headcount_bytes| {
            if headcount_bytes > 0 {
                headcount_total.checked_add(headcount_bytes)
            } else {
                None
            }
        })
}

pub(super) fn headcount_ratio_read(
    headcount_output: Option<i64>,
    headcount_base: Option<i64>,
) -> Option<f64> {
    headcount_quotient_read(headcount_output, headcount_base, 0, 1.0)
}

fn headcount_quotient_read(
    headcount_numerator: Option<i64>,
    headcount_denominator: Option<i64>,
    headcount_minimum: i64,
    headcount_scale: f64,
) -> Option<f64> {
    match (headcount_numerator, headcount_denominator) {
        (Some(headcount_numerator), Some(headcount_denominator))
            if headcount_numerator >= headcount_minimum && headcount_denominator > 0 =>
        {
            Some(headcount_numerator as f64 / (headcount_denominator as f64 * headcount_scale))
        }
        _ => None,
    }
}

fn headcount_span_read(
    headcount_item: &WaybillItem,
    headcount_moment: WaybillMoment,
) -> Option<i64> {
    let headcount_time = &headcount_item.waybill_run_state.waybill_run_time;
    let headcount_onset = WaybillEntrance::waybill_instant_read(headcount_time.waybill_start_time?);
    let headcount_end = WaybillEntrance::waybill_instant_read(
        headcount_time
            .waybill_finish_time
            .unwrap_or(headcount_moment),
    );
    i64::try_from(headcount_end - headcount_onset)
        .ok()
        .filter(|&headcount_span| headcount_span >= 0)
}

fn headcount_path_read(
    nomenclator_path_port: &dyn NomenclatorPathPort,
    headcount_path: &str,
) -> Option<[u8; 16]> {
    let headcount_input = headcount_path.trim();
    if headcount_input.is_empty() {
        return None;
    }
    let headcount_canonical_key = nomenclator_path_port.nomenclator_key_read(headcount_input);
    Some(
        headcount_bytes_update(HEADCOUNT_HASH_OFFSET, headcount_canonical_key.as_bytes())
            .to_be_bytes(),
    )
}

fn headcount_origin_read(
    nomenclator_path_port: &dyn NomenclatorPathPort,
    headcount_item: &WaybillItem,
) -> [u8; 16] {
    let headcount_source = headcount_item.waybill_source.trim();
    let headcount_anchor = if !headcount_source.is_empty() {
        Some(headcount_source)
    } else {
        let headcount_output = headcount_item.waybill_output_path.trim();
        (!headcount_output.is_empty()).then_some(headcount_output)
    };
    match headcount_anchor {
        Some(headcount_path) => {
            let headcount_canonical_key =
                nomenclator_path_port.nomenclator_key_read(headcount_path);
            headcount_pair_build(
                headcount_item.waybill_batch,
                headcount_canonical_key.as_bytes(),
            )
        }
        None => headcount_pair_build(
            headcount_item.waybill_batch,
            &headcount_item.waybill_identity,
        ),
    }
}

fn headcount_entry_build(
    nomenclator_path_port: &dyn NomenclatorPathPort,
    headcount_item: &WaybillItem,
) -> HeadcountEntry {
    HeadcountEntry {
        headcount_lineage: headcount_origin_read(nomenclator_path_port, headcount_item),
        headcount_output_key: headcount_path_read(
            nomenclator_path_port,
            &headcount_item.waybill_output_path,
        ),
        headcount_source_key: headcount_path_read(
            nomenclator_path_port,
            &headcount_item.waybill_source,
        ),
        headcount_merge_keys: headcount_item
            .waybill_merge_sources
            .iter()
            .map(|headcount_path| headcount_path_read(nomenclator_path_port, headcount_path))
            .collect(),
        headcount_item: headcount_item.clone(),
    }
}

fn headcount_pair_build(headcount_batch: [u8; 16], headcount_tail: &[u8]) -> [u8; 16] {
    let headcount_state = headcount_bytes_update(HEADCOUNT_HASH_OFFSET, &headcount_batch);
    let headcount_state = headcount_bytes_update(headcount_state, b"|");
    headcount_bytes_update(headcount_state, headcount_tail).to_be_bytes()
}

fn headcount_bytes_update(mut headcount_state: u128, headcount_bytes: &[u8]) -> u128 {
    for &headcount_byte in headcount_bytes {
        headcount_state ^= u128::from(headcount_byte);
        headcount_state = headcount_state.wrapping_mul(HEADCOUNT_HASH_FACTOR);
    }
    headcount_state
}
