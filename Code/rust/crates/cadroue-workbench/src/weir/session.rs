use alloc::{collections::BTreeMap, string::String, vec::Vec};

use crate::weir::contract::{
    WeirBoard, WeirClause, WeirContent, WeirForm, WeirJoin, WeirKind, WeirReason, WeirRule,
};

pub(super) type WeirBoardMap = BTreeMap<[u8; 16], WeirBoard>;

pub(super) fn weir_remainder_check(weir_boards: &WeirBoardMap, weir_tab: [u8; 16]) -> bool {
    weir_boards
        .get(&weir_tab)
        .is_some_and(|weir_board| weir_remainder_find(&weir_board.weir_board_rule).is_some())
}

pub(super) fn weir_board_append(
    weir_boards: &mut WeirBoardMap,
    weir_tab: [u8; 16],
    weir_rule_id: [u8; 16],
    weir_form: WeirForm,
) {
    let weir_rule_content = match weir_form {
        WeirForm::WeirFormFilename => WeirContent::WeirContentFilename {
            weir_filename_inclusion: weir_clause_build(WeirJoin::WeirJoinAbsence),
            weir_filename_prefix: weir_clause_build(WeirJoin::WeirJoinConjunction),
            weir_filename_end: weir_clause_build(WeirJoin::WeirJoinConjunction),
            weir_filename_extension: weir_clause_build(WeirJoin::WeirJoinConjunction),
        },
        WeirForm::WeirFormPattern => WeirContent::WeirContentPattern {
            weir_pattern_regex: String::new(),
            weir_whole_filename: false,
        },
        WeirForm::WeirFormRemainder => WeirContent::WeirContentRemainder,
    };
    let weir_rule = WeirRule {
        weir_rule_id,
        weir_rule_target: None,
        weir_rule_content,
    };
    let weir_board = weir_boards.entry(weir_tab).or_default();
    if weir_form != WeirForm::WeirFormRemainder
        && let Some(weir_position) = weir_remainder_find(&weir_board.weir_board_rule)
    {
        weir_board.weir_board_rule.insert(weir_position, weir_rule);
    } else {
        weir_board.weir_board_rule.push(weir_rule);
    }
    weir_board.weir_board_selection = Some(weir_rule_id);
}

pub(super) fn weir_board_clear(
    weir_boards: &mut WeirBoardMap,
    weir_tab: [u8; 16],
) -> Vec<[u8; 16]> {
    weir_boards.remove(&weir_tab);
    let mut weir_tabs = Vec::new();
    for (&weir_key, weir_board) in weir_boards {
        let mut weir_flag = false;
        for weir_rule in &mut weir_board.weir_board_rule {
            if weir_rule.weir_rule_target == Some(weir_tab) {
                weir_rule.weir_rule_target = None;
                weir_flag = true;
            }
        }
        if weir_flag {
            weir_tabs.push(weir_key);
        }
    }
    weir_tabs
}

pub(super) fn weir_board_replace(
    weir_boards: &mut WeirBoardMap,
    weir_tab: [u8; 16],
    weir_rules: Vec<WeirRule>,
) {
    let mut weir_entries = Vec::with_capacity(weir_rules.len());
    let mut weir_remainder = None;
    for mut weir_rule in weir_rules {
        weir_rule.weir_rule_target = weir_rule
            .weir_rule_target
            .filter(|&weir_key| weir_key != [0; 16] && weir_key != weir_tab);
        if matches!(
            weir_rule.weir_rule_content,
            WeirContent::WeirContentRemainder
        ) {
            if weir_remainder.is_none() {
                weir_remainder = Some(weir_rule);
            }
        } else {
            weir_entries.push(weir_rule);
        }
    }
    if let Some(weir_rule) = weir_remainder {
        weir_entries.push(weir_rule);
    }
    if weir_entries.is_empty() {
        weir_boards.remove(&weir_tab);
    } else {
        weir_boards.insert(
            weir_tab,
            WeirBoard {
                weir_board_rule: weir_entries,
                weir_board_selection: None,
            },
        );
    }
}

pub(super) fn weir_routes_read(weir_boards: &WeirBoardMap) -> Vec<([u8; 16], [u8; 16])> {
    let mut weir_routes = Vec::new();
    for (&weir_source, weir_board) in weir_boards {
        for weir_rule in &weir_board.weir_board_rule {
            if let Some(weir_target) = weir_rule.weir_rule_target {
                let weir_edge = (weir_source, weir_target);
                if !weir_routes.contains(&weir_edge) {
                    weir_routes.push(weir_edge);
                }
            }
        }
    }
    weir_routes
}

pub(super) fn weir_rule_remove(
    weir_boards: &mut WeirBoardMap,
    weir_tab: [u8; 16],
    weir_rule_id: [u8; 16],
) -> Result<(), WeirReason> {
    let weir_board = weir_board_find(weir_boards, weir_tab)?;
    let weir_index = weir_index_find(weir_board, weir_rule_id)?;
    weir_board.weir_board_rule.remove(weir_index);
    if weir_board.weir_board_selection == Some(weir_rule_id) {
        let weir_next_index = weir_index.min(weir_board.weir_board_rule.len().saturating_sub(1));
        weir_board.weir_board_selection = weir_board
            .weir_board_rule
            .get(weir_next_index)
            .map(|weir_rule| weir_rule.weir_rule_id);
    }
    Ok(())
}

pub(super) fn weir_rule_select(
    weir_boards: &mut WeirBoardMap,
    weir_tab: [u8; 16],
    weir_selection: Option<[u8; 16]>,
) -> Result<bool, WeirReason> {
    let weir_board = match weir_boards.get_mut(&weir_tab) {
        Some(weir_board) => weir_board,
        None if weir_selection.is_none() => return Ok(false),
        None => return Err(WeirReason::WeirUnknownReason),
    };
    if let Some(weir_rule_id) = weir_selection
        && !weir_board
            .weir_board_rule
            .iter()
            .any(|weir_rule| weir_rule.weir_rule_id == weir_rule_id)
    {
        return Err(WeirReason::WeirUnknownReason);
    }
    Ok(weir_field_replace(
        &mut weir_board.weir_board_selection,
        weir_selection,
    ))
}

pub(super) fn weir_rule_move(
    weir_boards: &mut WeirBoardMap,
    weir_tab: [u8; 16],
    weir_rule_id: [u8; 16],
    weir_index: usize,
) -> Result<bool, WeirReason> {
    let weir_board = weir_board_find(weir_boards, weir_tab)?;
    let weir_current = weir_index_find(weir_board, weir_rule_id)?;
    let weir_limit = weir_remainder_find(&weir_board.weir_board_rule)
        .unwrap_or(weir_board.weir_board_rule.len());
    if weir_current >= weir_limit || weir_index >= weir_limit {
        return Err(WeirReason::WeirReasonBoundary);
    }
    if weir_current == weir_index {
        return Ok(false);
    }
    let weir_rule = weir_board.weir_board_rule.remove(weir_current);
    weir_board.weir_board_rule.insert(weir_index, weir_rule);
    Ok(true)
}

pub(super) fn weir_clause_update(
    weir_boards: &mut WeirBoardMap,
    weir_tab: [u8; 16],
    weir_rule_id: [u8; 16],
    weir_kind: WeirKind,
    weir_value: &str,
) -> Result<bool, WeirReason> {
    let weir_clause = weir_clause_find(weir_boards, weir_tab, weir_rule_id, weir_kind)?;
    Ok(weir_value_replace(
        &mut weir_clause.weir_clause_value,
        weir_value,
    ))
}

pub(super) fn weir_clause_change(
    weir_boards: &mut WeirBoardMap,
    weir_tab: [u8; 16],
    weir_rule_id: [u8; 16],
    weir_kind: WeirKind,
    weir_case: bool,
) -> Result<bool, WeirReason> {
    let weir_clause = weir_clause_find(weir_boards, weir_tab, weir_rule_id, weir_kind)?;
    Ok(weir_field_replace(
        &mut weir_clause.weir_clause_case,
        weir_case,
    ))
}

pub(super) fn weir_clause_attach(
    weir_boards: &mut WeirBoardMap,
    weir_tab: [u8; 16],
    weir_rule_id: [u8; 16],
    weir_kind: WeirKind,
    weir_join: WeirJoin,
) -> Result<bool, WeirReason> {
    let weir_validity = match weir_kind {
        WeirKind::WeirKindInclusion => weir_join == WeirJoin::WeirJoinAbsence,
        WeirKind::WeirKindPrefix | WeirKind::WeirKindEnd | WeirKind::WeirKindExtension => {
            weir_join != WeirJoin::WeirJoinAbsence
        }
    };
    if !weir_validity {
        return Err(WeirReason::WeirReasonJoin);
    }
    let weir_clause = weir_clause_find(weir_boards, weir_tab, weir_rule_id, weir_kind)?;
    Ok(weir_field_replace(
        &mut weir_clause.weir_clause_join,
        weir_join,
    ))
}

pub(super) fn weir_pattern_parse(
    weir_boards: &mut WeirBoardMap,
    weir_tab: [u8; 16],
    weir_rule_id: [u8; 16],
    weir_pattern: &str,
) -> Result<bool, WeirReason> {
    let (weir_pattern_regex, _) = weir_pattern_find(weir_boards, weir_tab, weir_rule_id)?;
    Ok(weir_value_replace(weir_pattern_regex, weir_pattern))
}

pub(super) fn weir_pattern_match(
    weir_boards: &mut WeirBoardMap,
    weir_tab: [u8; 16],
    weir_rule_id: [u8; 16],
    weir_whole_filename: bool,
) -> Result<bool, WeirReason> {
    let (_, weir_current) = weir_pattern_find(weir_boards, weir_tab, weir_rule_id)?;
    Ok(weir_field_replace(weir_current, weir_whole_filename))
}

pub(super) fn weir_target_send(
    weir_boards: &mut WeirBoardMap,
    weir_tab: [u8; 16],
    weir_rule_id: [u8; 16],
    weir_target: Option<[u8; 16]>,
) -> Result<bool, WeirReason> {
    let weir_destination = weir_target.filter(|weir_key| *weir_key != [0; 16]);
    if weir_destination == Some(weir_tab) {
        return Err(WeirReason::WeirReasonUnsuitability);
    }
    let weir_rule = weir_rule_find(weir_boards, weir_tab, weir_rule_id)?;
    Ok(weir_field_replace(
        &mut weir_rule.weir_rule_target,
        weir_destination,
    ))
}

fn weir_remainder_find(weir_rules: &[WeirRule]) -> Option<usize> {
    weir_rules.iter().position(|weir_rule| {
        matches!(
            weir_rule.weir_rule_content,
            WeirContent::WeirContentRemainder
        )
    })
}

fn weir_clause_build(weir_clause_join: WeirJoin) -> WeirClause {
    WeirClause {
        weir_clause_value: String::new(),
        weir_clause_case: false,
        weir_clause_join,
    }
}

fn weir_field_replace<Value: PartialEq>(weir_slot: &mut Value, weir_value: Value) -> bool {
    if *weir_slot == weir_value {
        return false;
    }
    *weir_slot = weir_value;
    true
}

fn weir_value_replace(weir_slot: &mut String, weir_value: &str) -> bool {
    if weir_slot == weir_value {
        return false;
    }
    weir_slot.clear();
    weir_slot.push_str(weir_value);
    true
}

fn weir_index_find(weir_board: &WeirBoard, weir_rule_id: [u8; 16]) -> Result<usize, WeirReason> {
    weir_board
        .weir_board_rule
        .iter()
        .position(|weir_rule| weir_rule.weir_rule_id == weir_rule_id)
        .ok_or(WeirReason::WeirUnknownReason)
}

fn weir_board_find(
    weir_boards: &mut WeirBoardMap,
    weir_tab: [u8; 16],
) -> Result<&mut WeirBoard, WeirReason> {
    weir_boards
        .get_mut(&weir_tab)
        .ok_or(WeirReason::WeirUnknownReason)
}

fn weir_rule_find(
    weir_boards: &mut WeirBoardMap,
    weir_tab: [u8; 16],
    weir_rule_id: [u8; 16],
) -> Result<&mut WeirRule, WeirReason> {
    let weir_board = weir_board_find(weir_boards, weir_tab)?;
    weir_board
        .weir_board_rule
        .iter_mut()
        .find(|weir_rule| weir_rule.weir_rule_id == weir_rule_id)
        .ok_or(WeirReason::WeirUnknownReason)
}

fn weir_pattern_find(
    weir_boards: &mut WeirBoardMap,
    weir_tab: [u8; 16],
    weir_rule_id: [u8; 16],
) -> Result<(&mut String, &mut bool), WeirReason> {
    let weir_rule = weir_rule_find(weir_boards, weir_tab, weir_rule_id)?;
    let WeirContent::WeirContentPattern {
        weir_pattern_regex,
        weir_whole_filename,
    } = &mut weir_rule.weir_rule_content
    else {
        return Err(WeirReason::WeirReasonMismatch);
    };
    Ok((weir_pattern_regex, weir_whole_filename))
}

fn weir_clause_find(
    weir_boards: &mut WeirBoardMap,
    weir_tab: [u8; 16],
    weir_rule_id: [u8; 16],
    weir_kind: WeirKind,
) -> Result<&mut WeirClause, WeirReason> {
    let weir_rule = weir_rule_find(weir_boards, weir_tab, weir_rule_id)?;
    let WeirContent::WeirContentFilename {
        weir_filename_inclusion,
        weir_filename_prefix,
        weir_filename_end,
        weir_filename_extension,
    } = &mut weir_rule.weir_rule_content
    else {
        return Err(WeirReason::WeirReasonMismatch);
    };
    Ok(match weir_kind {
        WeirKind::WeirKindInclusion => weir_filename_inclusion,
        WeirKind::WeirKindPrefix => weir_filename_prefix,
        WeirKind::WeirKindEnd => weir_filename_end,
        WeirKind::WeirKindExtension => weir_filename_extension,
    })
}
