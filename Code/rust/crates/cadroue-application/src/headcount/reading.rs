use super::{contract::*, detail};
use crate::wharf::contract::{WharfKind, WharfState};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};
use cadroue_domain::{
    headcount::contract as domain,
    waybill::contract::{WaybillItem, WaybillKind},
};

pub(super) fn headcount_entry_find(
    headcount_snapshot: &HeadcountSnapshot,
    headcount_identity: [u8; 16],
) -> Option<&HeadcountEntry> {
    let mut headcount_list =
        headcount_snapshot
            .headcount_entry_list
            .iter()
            .filter(|headcount_entry| {
                headcount_entry.headcount_item.wharf_identity == headcount_identity
            });
    let headcount_entry = headcount_list.next()?;
    headcount_list.next().is_none().then_some(headcount_entry)
}
pub(super) fn headcount_reading_build(
    headcount_cards: &[domain::HeadcountCard],
    headcount_list: &[(&HeadcountEntry, f64, &str, &str)],
) -> Option<HeadcountReading> {
    let headcount_index: BTreeMap<_, _> = headcount_list
        .iter()
        .map(|headcount_row| {
            (
                headcount_row.0.headcount_item.wharf_identity,
                *headcount_row,
            )
        })
        .collect();
    if headcount_index.len() != headcount_list.len() {
        return None;
    }
    let mut headcount_reading = HeadcountReading::default();
    for headcount_card in headcount_cards {
        let headcount_summary = &headcount_card.headcount_summary;
        let mut headcount_sheet = HeadcountSheet {
            headcount_batch: headcount_card.headcount_batch,
            headcount_opening: headcount_summary
                .headcount_opening
                .map(detail::headcount_stamp_read),
            headcount_input_number: headcount_summary.headcount_input_number,
            headcount_completion: headcount_summary.headcount_completion,
            headcount_selection: false,
            headcount_folios: Vec::new(),
        };
        for headcount_file in &headcount_card.headcount_files {
            let mut headcount_folio = HeadcountFolio {
                headcount_name: None,
                headcount_lines: Vec::new(),
            };
            for headcount_link in &headcount_file.headcount_links {
                let &(headcount_entry, headcount_length, headcount_source, headcount_output) =
                    headcount_index.get(&headcount_link.headcount_identity)?;
                if headcount_folio.headcount_lines.is_empty() {
                    let headcount_leaf = if headcount_file.headcount_subject {
                        headcount_output
                    } else {
                        headcount_source
                    };
                    if !headcount_leaf.is_empty() {
                        headcount_folio.headcount_name = Some(String::from(headcount_leaf));
                    }
                }
                let headcount_line =
                    headcount_line_build(headcount_entry, headcount_link, headcount_length);
                headcount_reading.headcount_reading_activity |= headcount_line.headcount_condition
                    == HeadcountCondition::HeadcountConditionRunning;
                headcount_reading
                    .headcount_reading_order
                    .push(headcount_line.headcount_identity);
                headcount_folio.headcount_lines.push(headcount_line);
            }
            headcount_sheet.headcount_folios.push(headcount_folio);
        }
        headcount_reading
            .headcount_reading_sheets
            .push(headcount_sheet);
    }
    Some(headcount_reading)
}

fn headcount_line_build(
    headcount_entry: &HeadcountEntry,
    headcount_link: &domain::HeadcountLink,
    headcount_length: f64,
) -> HeadcountLine {
    let headcount_item = &headcount_entry.headcount_item;
    let headcount_state = &headcount_item.wharf_run_state;
    HeadcountLine {
        headcount_identity: headcount_item.wharf_identity,
        headcount_kind: match headcount_item.wharf_kind {
            WharfKind::WharfKindAudio => HeadcountKind::HeadcountKindAudio,
            WharfKind::WharfKindCombination => HeadcountKind::HeadcountKindCombination,
            WharfKind::WharfKindDivision => HeadcountKind::HeadcountKindDivision,
            WharfKind::WharfKindEdit => HeadcountKind::HeadcountKindEdit,
            WharfKind::WharfKindFix => HeadcountKind::HeadcountKindFix,
            WharfKind::WharfKindConversion => HeadcountKind::HeadcountKindConversion,
        },
        headcount_tab: headcount_entry.headcount_tab.clone(),
        headcount_source_tab: headcount_entry.headcount_source_tab,
        headcount_name: (!headcount_item.wharf_output_name.is_empty())
            .then(|| headcount_item.wharf_output_name.clone()),
        headcount_line_destination: headcount_item.wharf_output_path.clone(),
        headcount_line_runner: headcount_entry.headcount_runner,
        headcount_line_measurement: headcount_length == 0.0
            && (headcount_entry
                .headcount_source_fact
                .headcount_measurement_flag
                || headcount_entry
                    .headcount_output_fact
                    .headcount_measurement_flag),
        headcount_urgency: headcount_entry.headcount_urgency,
        headcount_length,
        headcount_fraction: headcount_state.wharf_run_fraction,
        headcount_condition: headcount_condition_read(headcount_state.wharf_state),
        headcount_keeper: headcount_entry.headcount_keeper,
        headcount_ratio: headcount_link.headcount_ratio,
        headcount_stage: headcount_link.headcount_stage,
        headcount_subject: headcount_link.headcount_subject,
        headcount_selection: false,
    }
}

pub(super) fn headcount_condition_read(headcount_state: WharfState) -> HeadcountCondition {
    match headcount_state {
        WharfState::WharfPendingState => HeadcountCondition::HeadcountPendingCondition,
        WharfState::WharfStateRunning => HeadcountCondition::HeadcountConditionRunning,
        WharfState::WharfStateCompletion => HeadcountCondition::HeadcountConditionCompletion,
        WharfState::WharfStateFailure => HeadcountCondition::HeadcountConditionFailure,
        WharfState::WharfStateCancellation => HeadcountCondition::HeadcountConditionCancellation,
        WharfState::WharfStateBlockage => HeadcountCondition::HeadcountConditionBlockage,
        WharfState::WharfUnresolvedState => HeadcountCondition::HeadcountUnresolvedCondition,
        WharfState::WharfPartialState => HeadcountCondition::HeadcountPartialCondition,
    }
}
pub(super) fn headcount_source_read(headcount_item: &WaybillItem) -> Vec<&str> {
    if headcount_item.waybill_kind == WaybillKind::WaybillKindCombination {
        headcount_item
            .waybill_merge_sources
            .iter()
            .map(String::as_str)
            .collect()
    } else {
        Vec::from([headcount_item.waybill_source.as_str()])
    }
}
pub(super) fn headcount_batch_build(
    headcount_card: &domain::HeadcountCard,
    headcount_meter: domain::HeadcountMeter,
    headcount_source: Vec<(String, &str)>,
    headcount_output: Vec<(String, &str)>,
) -> HeadcountBatch {
    let headcount_summary = &headcount_card.headcount_summary;
    HeadcountBatch {
        headcount_meter: detail::headcount_meter_convert(headcount_meter),
        headcount_source_total: headcount_summary.headcount_source_total,
        headcount_output_total: headcount_summary.headcount_output_total,
        headcount_sources: headcount_output_read(&headcount_source, &headcount_output),
        headcount_outputs: headcount_output_read(&headcount_output, &headcount_source),
        headcount_completion_number: headcount_summary.headcount_completion_number,
    }
}
fn headcount_output_read(
    headcount_list: &[(String, &str)],
    headcount_group: &[(String, &str)],
) -> Vec<String> {
    let mut headcount_index: BTreeSet<_> = headcount_group
        .iter()
        .map(|(headcount_key, _)| headcount_key.as_str())
        .collect();
    headcount_list
        .iter()
        .filter_map(|(headcount_key, headcount_path)| {
            headcount_index
                .insert(headcount_key.as_str())
                .then(|| String::from(*headcount_path))
        })
        .collect()
}
