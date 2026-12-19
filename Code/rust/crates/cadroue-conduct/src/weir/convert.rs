use alloc::vec::Vec;

use cadroue_workbench::sortie::contract::SortieGesture;
use cadroue_workbench::weir::contract::{
    WeirClause, WeirContent, WeirForm, WeirJoin, WeirKind, WeirReason, WeirRule,
};

use crate::weir::contract::{
    WeirClauseItem, WeirRuleItem, WeirTarget, WeirTargetItem, WeirView, WeirViewItem, WeirViewSink,
};

pub(super) const fn weir_reason_convert(weir_reason: WeirReason) -> u8 {
    match weir_reason {
        WeirReason::WeirReasonAbsence => 2,
        WeirReason::WeirReasonUnsuitability => 3,
        WeirReason::WeirUnknownReason => 4,
        WeirReason::WeirReasonMismatch => 5,
        WeirReason::WeirReasonJoin => 6,
        WeirReason::WeirReasonDuplicate => 7,
        WeirReason::WeirUnreachableReason => 8,
        WeirReason::WeirReasonBoundary => 9,
    }
}

pub(super) fn weir_status_convert(
    weir_result: Result<bool, WeirReason>,
    weir_count: &mut usize,
) -> u8 {
    match weir_result {
        Ok(weir_flag) => {
            *weir_count = usize::from(weir_flag);
            1
        }
        Err(weir_reason) => {
            *weir_count = 0;
            weir_reason_convert(weir_reason)
        }
    }
}

pub(super) const fn weir_form_convert(weir_form: u8) -> Result<WeirForm, WeirReason> {
    match weir_form {
        0 => Ok(WeirForm::WeirFormFilename),
        1 => Ok(WeirForm::WeirFormPattern),
        2 => Ok(WeirForm::WeirFormRemainder),
        _ => Err(WeirReason::WeirReasonUnsuitability),
    }
}

pub(super) const fn weir_kind_convert(weir_kind: u8) -> Result<WeirKind, WeirReason> {
    match weir_kind {
        0 => Ok(WeirKind::WeirKindInclusion),
        1 => Ok(WeirKind::WeirKindPrefix),
        2 => Ok(WeirKind::WeirKindEnd),
        3 => Ok(WeirKind::WeirKindExtension),
        _ => Err(WeirReason::WeirReasonUnsuitability),
    }
}

pub(super) const fn weir_join_convert(weir_join: u8) -> Result<WeirJoin, WeirReason> {
    match weir_join {
        0 => Ok(WeirJoin::WeirJoinAbsence),
        1 => Ok(WeirJoin::WeirJoinConjunction),
        2 => Ok(WeirJoin::WeirJoinDisjunction),
        _ => Err(WeirReason::WeirReasonJoin),
    }
}

pub(super) const fn weir_gesture_convert(weir_gesture: u8) -> Result<SortieGesture, WeirReason> {
    match weir_gesture {
        0 => Ok(SortieGesture::SortieGestureList),
        1 => Ok(SortieGesture::SortieGestureExecution),
        2 => Ok(SortieGesture::SortieGestureTotality),
        _ => Err(WeirReason::WeirReasonUnsuitability),
    }
}

fn weir_clause_build(weir_clause: &WeirClause) -> WeirClauseItem {
    WeirClauseItem {
        weir_value_byte: weir_clause.weir_clause_value.as_ptr(),
        weir_value_length: weir_clause.weir_clause_value.len(),
        weir_clause_case: u8::from(weir_clause.weir_clause_case),
        weir_clause_join: match weir_clause.weir_clause_join {
            WeirJoin::WeirJoinAbsence => 0,
            WeirJoin::WeirJoinConjunction => 1,
            WeirJoin::WeirJoinDisjunction => 2,
        },
    }
}

fn weir_rule_build(weir_rule: &WeirRule) -> WeirRuleItem {
    let weir_clause = WeirClauseItem {
        weir_value_byte: "".as_ptr(),
        weir_value_length: 0,
        weir_clause_case: 0,
        weir_clause_join: 0,
    };
    let mut weir_item = WeirRuleItem {
        weir_rule_id: weir_rule.weir_rule_id,
        weir_target_presence: u8::from(weir_rule.weir_rule_target.is_some()),
        weir_target_tab: weir_rule.weir_rule_target.unwrap_or([0; 16]),
        weir_rule_form: 0,
        weir_inclusion: weir_clause,
        weir_prefix: weir_clause,
        weir_end: weir_clause,
        weir_extension: weir_clause,
        weir_pattern_byte: "".as_ptr(),
        weir_pattern_length: 0,
        weir_whole_filename: 0,
    };
    match &weir_rule.weir_rule_content {
        WeirContent::WeirContentFilename {
            weir_filename_inclusion,
            weir_filename_prefix,
            weir_filename_end,
            weir_filename_extension,
        } => {
            weir_item.weir_rule_form = 0;
            weir_item.weir_inclusion = weir_clause_build(weir_filename_inclusion);
            weir_item.weir_prefix = weir_clause_build(weir_filename_prefix);
            weir_item.weir_end = weir_clause_build(weir_filename_end);
            weir_item.weir_extension = weir_clause_build(weir_filename_extension);
        }
        WeirContent::WeirContentPattern {
            weir_pattern_regex,
            weir_whole_filename,
        } => {
            weir_item.weir_rule_form = 1;
            weir_item.weir_pattern_byte = weir_pattern_regex.as_ptr();
            weir_item.weir_pattern_length = weir_pattern_regex.len();
            weir_item.weir_whole_filename = u8::from(*weir_whole_filename);
        }
        WeirContent::WeirContentRemainder => {
            weir_item.weir_rule_form = 2;
        }
    }
    weir_item
}

fn weir_target_build(weir_target: &WeirTarget) -> WeirTargetItem {
    let weir_name_presence = u8::from(weir_target.weir_target_name.is_some());
    let weir_name = weir_target.weir_target_name.as_deref().unwrap_or("");
    WeirTargetItem {
        weir_target_id: weir_target.weir_target_id,
        weir_target_kind: weir_target.weir_target_kind as u8,
        weir_ordinal_presence: u8::from(weir_target.weir_target_ordinal.is_some()),
        weir_ordinal: weir_target.weir_target_ordinal.unwrap_or(0),
        weir_name_presence,
        weir_name_byte: weir_name.as_ptr(),
        weir_name_length: weir_name.len(),
    }
}

pub(super) unsafe fn weir_view_send(
    weir_view: WeirView,
    conduct_context: isize,
    weir_sink: WeirViewSink,
) -> u8 {
    let weir_rules: Vec<WeirRuleItem> = weir_view
        .weir_view_rule
        .iter()
        .map(weir_rule_build)
        .collect();
    let weir_targets: Vec<WeirTargetItem> = weir_view
        .weir_view_target
        .iter()
        .map(weir_target_build)
        .collect();
    let weir_item = WeirViewItem {
        weir_selection_presence: u8::from(weir_view.weir_view_selection.is_some()),
        weir_selection_id: weir_view.weir_view_selection.unwrap_or([0; 16]),
        weir_rule_pointer: weir_rules.as_ptr(),
        weir_rule_count: weir_rules.len(),
        weir_target_pointer: weir_targets.as_ptr(),
        weir_target_count: weir_targets.len(),
    };
    unsafe { weir_sink(conduct_context, &weir_item) };
    1
}
