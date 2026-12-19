use alloc::string::String;
use alloc::vec::Vec;

use cadroue_workbench::covey::contract::{
    CoveyBoard, CoveyMatchMode, CoveyMode, CoveyNaming, CoveyReason,
};
use cadroue_workbench::quire::contract::QuireKind;

use crate::covey::contract::{CoveyBoardSink, CoveyBoardView, CoveyGroupItem};

pub(super) const fn covey_mode_parse(covey_input: u8) -> Result<CoveyMode, CoveyReason> {
    match covey_input {
        0 => Ok(CoveyMode::CoveyModeManual),
        1 => Ok(CoveyMode::CoveyModeAuto),
        _ => Err(CoveyReason::CoveyReasonUnsuitability),
    }
}

pub(super) const fn covey_criterion_parse(covey_input: u8) -> Result<CoveyMatchMode, CoveyReason> {
    match covey_input {
        0 => Ok(CoveyMatchMode::CoveyStrictMode),
        1 => Ok(CoveyMatchMode::CoveyLooseMode),
        _ => Err(CoveyReason::CoveyReasonUnsuitability),
    }
}

pub(super) const fn covey_naming_parse(covey_input: u8) -> Result<CoveyNaming, CoveyReason> {
    match covey_input {
        0 => Ok(CoveyNaming::CoveyFirstNaming),
        1 => Ok(CoveyNaming::CoveyNamingBase),
        _ => Err(CoveyReason::CoveyReasonUnsuitability),
    }
}

pub(super) const fn covey_reason_convert(covey_reason: CoveyReason) -> u8 {
    match covey_reason {
        CoveyReason::CoveyReasonAbsence => 3,
        CoveyReason::CoveyReasonUnsuitability => 4,
        CoveyReason::CoveyReasonEmptiness => 6,
        CoveyReason::CoveyReasonUnavailability => 10,
    }
}

pub(super) const fn covey_flag_convert(covey_result: Result<bool, CoveyReason>) -> u8 {
    match covey_result {
        Ok(true) => 1,
        Ok(false) => 2,
        Err(covey_reason) => covey_reason_convert(covey_reason),
    }
}

pub(super) fn covey_tab_check(covey_kind: Option<QuireKind>) -> Result<(), CoveyReason> {
    match covey_kind {
        Some(QuireKind::QuireKindMerger) => Ok(()),
        Some(_) => Err(CoveyReason::CoveyReasonUnsuitability),
        None => Err(CoveyReason::CoveyReasonAbsence),
    }
}

pub(super) fn covey_word_check(covey_input: &str) -> Result<&str, CoveyReason> {
    let covey_item = covey_input.trim();
    if covey_item.is_empty() {
        return Err(CoveyReason::CoveyReasonEmptiness);
    }
    Ok(covey_item)
}

pub(super) fn covey_paths_check(covey_paths: &[String]) -> Result<Vec<String>, CoveyReason> {
    let covey_clean_paths: Vec<String> = covey_paths
        .iter()
        .map(|covey_path| covey_path.trim())
        .filter(|covey_path| !covey_path.is_empty())
        .map(String::from)
        .collect();
    if covey_clean_paths.is_empty() {
        return Err(CoveyReason::CoveyReasonEmptiness);
    }
    Ok(covey_clean_paths)
}

pub(super) unsafe fn covey_board_send(
    covey_board: &CoveyBoard,
    covey_group_items: &[CoveyGroupItem],
    conduct_context: isize,
    covey_sink: CoveyBoardSink,
) {
    let covey_view = CoveyBoardView {
        covey_board_mode: u8::from(matches!(
            covey_board.covey_board_mode,
            CoveyMode::CoveyModeAuto
        )),
        covey_board_criterion: u8::from(matches!(
            covey_board.covey_board_criterion,
            CoveyMatchMode::CoveyLooseMode
        )),
        covey_board_naming: u8::from(matches!(
            covey_board.covey_board_naming,
            CoveyNaming::CoveyNamingBase
        )),
        covey_board_groups: covey_group_items.as_ptr(),
        covey_group_count: covey_group_items.len(),
    };
    unsafe { covey_sink(conduct_context, &covey_view) };
}
