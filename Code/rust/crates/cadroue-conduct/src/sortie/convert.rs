use alloc::vec::Vec;

use cadroue_workbench::sortie::contract::{
    SortieFace, SortieOption, SortieReason, SortieRefusal, SortieRowStatus, SortieStartRefusal,
    SortieTarget,
};

use crate::sortie::contract::*;

pub(super) const fn sortie_target_convert(
    sortie_kind: u8,
    sortie_destination: [u8; 16],
) -> Result<SortieTarget, SortieReason> {
    match sortie_kind {
        0 => Ok(SortieTarget::SortieTargetAbsence),
        1 => Ok(SortieTarget::SortieTargetEnding),
        2 => Ok(SortieTarget::SortieTargetTab(sortie_destination)),
        _ => Err(SortieReason::SortieReasonIncompatibility),
    }
}

pub(super) const fn sortie_reason_convert(sortie_reason: SortieReason) -> u8 {
    match sortie_reason {
        SortieReason::SortieReasonAbsence => 2,
        SortieReason::SortieReasonIncompatibility => 4,
        SortieReason::SortieReasonIdentifier => 9,
        SortieReason::SortieReasonCycle => 11,
    }
}

pub(super) fn sortie_status_convert(
    sortie_result: Result<bool, SortieReason>,
    sortie_count: &mut usize,
) -> u8 {
    match sortie_result {
        Ok(sortie_flag) => {
            *sortie_count = usize::from(sortie_flag);
            1
        }
        Err(sortie_reason) => {
            *sortie_count = 0;
            sortie_reason_convert(sortie_reason)
        }
    }
}

const fn sortie_target_split(sortie_target: SortieTarget) -> (u8, [u8; 16]) {
    match sortie_target {
        SortieTarget::SortieTargetAbsence => (0, [0; 16]),
        SortieTarget::SortieTargetEnding => (1, [0; 16]),
        SortieTarget::SortieTargetTab(sortie_destination) => (2, sortie_destination),
    }
}

fn sortie_option_build(sortie_option: &SortieOption) -> SortieOptionItem {
    let (sortie_target_kind, sortie_target_tab) =
        sortie_target_split(sortie_option.sortie_option_target);
    let sortie_name_presence = u8::from(sortie_option.sortie_option_name.is_some());
    let sortie_name = sortie_option.sortie_option_name.as_deref().unwrap_or("");
    SortieOptionItem {
        sortie_target_kind,
        sortie_target_tab,
        sortie_kind_presence: u8::from(sortie_option.sortie_option_kind.is_some()),
        sortie_kind: sortie_option
            .sortie_option_kind
            .map_or(0, |quire_kind| quire_kind as u8),
        sortie_ordinal_presence: u8::from(sortie_option.sortie_option_ordinal.is_some()),
        sortie_ordinal: sortie_option.sortie_option_ordinal.unwrap_or(0),
        sortie_name_presence,
        sortie_name_byte: sortie_name.as_ptr(),
        sortie_name_length: sortie_name.len(),
    }
}

pub(super) unsafe fn sortie_face_send(
    sortie_face: SortieFace,
    sortie_context: isize,
    sortie_sink: SortieFaceSink,
) -> u8 {
    let sortie_options: Vec<SortieOptionItem> = sortie_face
        .sortie_face_options
        .iter()
        .map(sortie_option_build)
        .collect();
    let (sortie_target_kind, sortie_target_tab) =
        sortie_target_split(sortie_face.sortie_face_target);
    let sortie_item = SortieFaceItem {
        sortie_target_kind,
        sortie_target_tab,
        sortie_automation: u8::from(sortie_face.sortie_face_automation),
        sortie_visibility: u8::from(sortie_face.sortie_face_visibility),
        sortie_auto_visibility: u8::from(sortie_face.sortie_auto_visibility),
        sortie_option_pointer: sortie_options.as_ptr(),
        sortie_option_count: sortie_options.len(),
    };
    unsafe { sortie_sink(sortie_context, &sortie_item) };
    1
}

pub(super) fn sortie_refusal_convert(sortie_reason: SortieRefusal) -> u8 {
    sortie_reason as u8 + 1
}

pub(super) fn sortie_start_convert(sortie_start_reason: SortieStartRefusal) -> u8 {
    sortie_start_reason as u8 + 10
}

pub(super) fn sortie_status_read(sortie_status: SortieRowStatus) -> (u8, u8) {
    match sortie_status {
        SortieRowStatus::SortieRowAcceptance => (0, 0),
        SortieRowStatus::SortieRowSkip(sortie_skip) => (1, sortie_skip as u8),
        SortieRowStatus::SortieRowRefusal(_) => (2, 0),
        SortieRowStatus::SortieRowUncertainty => (3, 0),
    }
}
