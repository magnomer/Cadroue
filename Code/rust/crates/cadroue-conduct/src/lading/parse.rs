use alloc::{string::String, vec::Vec};

use cadroue_workbench::lading::contract::LadingEntry;
use cadroue_workbench::quire::contract::QuireKind;

use crate::lading::contract::LadingEntryItem;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum LadingReason {
    LadingReasonAbsence,
    LadingReasonEmptiness,
    LadingReasonUnsuitability,
    LadingReasonUnavailability,
}

pub(super) const fn lading_reason_convert(lading_reason: LadingReason) -> u8 {
    match lading_reason {
        LadingReason::LadingReasonAbsence => 3,
        LadingReason::LadingReasonEmptiness => 4,
        LadingReason::LadingReasonUnsuitability => 5,
        LadingReason::LadingReasonUnavailability => 6,
    }
}

pub(super) fn lading_tab_check(lading_kind: Option<QuireKind>) -> Result<(), LadingReason> {
    match lading_kind {
        Some(QuireKind::QuireKindBatch) => Err(LadingReason::LadingReasonUnsuitability),
        Some(_) => Ok(()),
        None => Err(LadingReason::LadingReasonAbsence),
    }
}

pub(super) fn lading_items_filter<'input>(
    lading_items: impl Iterator<Item = &'input str>,
) -> Vec<String> {
    lading_items
        .map(str::trim)
        .filter(|lading_item| !lading_item.is_empty())
        .map(String::from)
        .collect()
}

pub(super) fn lading_entries_convert(lading_entries: &[LadingEntry]) -> Vec<LadingEntryItem> {
    lading_entries
        .iter()
        .map(|lading_entry| LadingEntryItem {
            lading_entry_number: lading_entry.lading_entry_number,
            lading_path_bytes: lading_entry.lading_entry_path.as_ptr(),
            lading_path_length: lading_entry.lading_entry_path.len(),
            lading_entry_seal: u8::from(lading_entry.lading_entry_seal),
        })
        .collect()
}
