use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

use crate::covey::CoveySession;
use crate::covey::contract::{
    CoveyBoard, CoveyEvaluation, CoveyGroup, CoveyMatchMode, CoveyMode, CoveyNaming, CoveyPlan,
    CoveyReason, CoveySetting, CoveySkip,
};

pub(super) fn covey_setting_resolve(
    covey_session: &CoveySession,
    covey_tab: [u8; 16],
    covey_setting: CoveySetting<'_>,
) -> Option<(CoveyMode, CoveyMatchMode, CoveyNaming)> {
    let (covey_mode, covey_criterion, covey_naming) = covey_session
        .covey_board_table
        .get(&covey_tab)
        .map_or_else(Default::default, |covey_data| {
            (
                covey_data.covey_board_mode,
                covey_data.covey_board_criterion,
                covey_data.covey_board_naming,
            )
        });
    match covey_setting {
        CoveySetting::CoveyModeSetting(covey_value) if covey_mode != covey_value => {
            Some((covey_value, covey_criterion, covey_naming))
        }
        CoveySetting::CoveyCriterionSetting(covey_value) if covey_criterion != covey_value => {
            Some((covey_mode, covey_value, covey_naming))
        }
        CoveySetting::CoveyNamingSetting(covey_value) if covey_naming != covey_value => {
            Some((covey_mode, covey_criterion, covey_value))
        }
        _ => None,
    }
}

pub(super) fn covey_mode_read<'covey>(
    covey_session: &'covey CoveySession,
    covey_tab: [u8; 16],
    covey_stamp: impl Iterator<Item = (&'covey String, bool)>,
    covey_mode: Option<(CoveyMatchMode, Option<CoveyNaming>, bool)>,
) -> Option<(CoveyMatchMode, CoveyNaming, bool)> {
    let covey_board = covey_session.covey_board_table.get(&covey_tab);
    match covey_mode {
        Some((covey_criterion, covey_naming, covey_stamp_flag)) => {
            let covey_naming = covey_naming.unwrap_or_else(|| {
                covey_board.map_or(CoveyNaming::default(), |covey_board| {
                    covey_board.covey_board_naming
                })
            });
            Some((covey_criterion, covey_naming, covey_stamp_flag))
        }
        None => {
            let covey_board = covey_board?;
            if covey_board.covey_board_mode != CoveyMode::CoveyModeAuto
                || covey_session
                    .covey_stamp_table
                    .get(&covey_tab)
                    .is_some_and(|covey_entry| {
                        covey_entry
                            .iter()
                            .map(|(covey_path, covey_seal)| (covey_path, *covey_seal))
                            .eq(covey_stamp)
                    })
            {
                return None;
            }
            let covey_criterion = covey_board.covey_board_criterion;
            Some((covey_criterion, covey_board.covey_board_naming, true))
        }
    }
}

pub(super) fn covey_setting_update(
    covey_board: &mut CoveyBoard,
    covey_setting: CoveySetting<'_>,
) -> bool {
    match covey_setting {
        CoveySetting::CoveyModeSetting(covey_mode) => {
            covey_field_update(&mut covey_board.covey_board_mode, covey_mode)
        }
        CoveySetting::CoveyCriterionSetting(covey_criterion) => {
            covey_field_update(&mut covey_board.covey_board_criterion, covey_criterion)
        }
        CoveySetting::CoveyNamingSetting(covey_naming) => {
            covey_field_update(&mut covey_board.covey_board_naming, covey_naming)
        }
        _ => false,
    }
}

pub(super) fn covey_board_update(
    covey_session: &mut CoveySession,
    covey_tab: [u8; 16],
    covey_pending_setting: Option<CoveySetting<'_>>,
    covey_groups: Option<Vec<CoveyGroup>>,
    covey_stamp: Option<Vec<(String, bool)>>,
) -> bool {
    let covey_board = covey_session
        .covey_board_table
        .entry(covey_tab)
        .or_default();
    let covey_setting_flag = covey_pending_setting
        .is_some_and(|covey_setting| covey_setting_update(covey_board, covey_setting));
    let covey_groups_flag = covey_groups.is_some_and(|covey_groups| {
        covey_field_update(&mut covey_board.covey_board_group, covey_groups)
    });
    if let Some(covey_stamp) = covey_stamp {
        covey_session
            .covey_stamp_table
            .insert(covey_tab, covey_stamp);
    }
    covey_setting_flag || covey_groups_flag
}

pub(super) fn covey_group_create(
    covey_board: &mut CoveyBoard,
    covey_id: [u8; 16],
    covey_source: Option<[u8; 16]>,
    covey_name: String,
    covey_paths: Vec<(String, String)>,
    covey_source_keys: &BTreeMap<String, String>,
) -> Result<CoveyGroup, CoveyReason> {
    let mut covey_keys = BTreeSet::new();
    let mut covey_entries = Vec::new();
    for (covey_path, covey_key) in covey_paths {
        if covey_keys.insert(covey_key.clone()) {
            covey_entries.push((covey_path, covey_key));
        }
    }
    if covey_entries.is_empty() {
        return Err(CoveyReason::CoveyReasonEmptiness);
    }
    if let Some(covey_source_id) = covey_source {
        let covey_origin = covey_group_find(covey_board, covey_source_id)?;
        let covey_origin_keys: BTreeSet<&str> = covey_origin
            .covey_group_path
            .iter()
            .filter_map(|covey_path| covey_source_keys.get(covey_path).map(String::as_str))
            .collect();
        covey_entries.retain(|(_, covey_key)| covey_origin_keys.contains(covey_key.as_str()));
        if covey_entries.is_empty() {
            return Err(CoveyReason::CoveyReasonAbsence);
        }
        covey_paths_filter(covey_origin, covey_source_keys, |covey_key| {
            covey_keys.contains(covey_key)
        });
    }
    let covey_members = covey_entries
        .into_iter()
        .map(|(covey_path, _)| covey_path)
        .collect();
    let covey_group = CoveyGroup {
        covey_group_id: covey_id,
        covey_group_name: covey_name,
        covey_group_path: covey_members,
    };
    covey_board.covey_board_group.push(covey_group.clone());
    Ok(covey_group)
}

pub(super) fn covey_group_insert(
    covey_board: &mut CoveyBoard,
    covey_group_id: [u8; 16],
    covey_index: usize,
    covey_paths: Vec<(String, String)>,
    covey_existing_keys: &BTreeMap<String, String>,
) -> Result<bool, CoveyReason> {
    let covey_group = covey_group_find(covey_board, covey_group_id)?;
    let mut covey_keys: BTreeSet<String> = covey_group
        .covey_group_path
        .iter()
        .filter_map(|covey_path| covey_existing_keys.get(covey_path).cloned())
        .collect();
    let mut covey_position = covey_index.min(covey_group.covey_group_path.len());
    let mut covey_flag = false;
    for (covey_path, covey_key) in covey_paths {
        if covey_keys.insert(covey_key) {
            covey_group
                .covey_group_path
                .insert(covey_position, covey_path);
            covey_position += 1;
            covey_flag = true;
        }
    }
    Ok(covey_flag)
}

pub(super) fn covey_group_move(
    covey_board: &mut CoveyBoard,
    covey_source_id: [u8; 16],
    covey_target_id: [u8; 16],
    covey_target_key: &str,
    covey_index: usize,
    covey_key_table: &BTreeMap<String, String>,
) -> Result<bool, CoveyReason> {
    let covey_key_match = |covey_path: &String| {
        covey_key_table
            .get(covey_path)
            .is_some_and(|covey_key| covey_key == covey_target_key)
    };
    let covey_source = covey_group_find(covey_board, covey_source_id)?;
    let covey_item_index = covey_source
        .covey_group_path
        .iter()
        .position(covey_key_match)
        .ok_or(CoveyReason::CoveyReasonAbsence)?;
    if covey_source_id == covey_target_id {
        let covey_target_slot =
            covey_index.min(covey_source.covey_group_path.len().saturating_sub(1));
        if covey_item_index == covey_target_slot {
            return Ok(false);
        }
        let covey_entry = covey_source.covey_group_path.remove(covey_item_index);
        covey_source
            .covey_group_path
            .insert(covey_target_slot, covey_entry);
        return Ok(true);
    }
    covey_group_find(covey_board, covey_target_id)?;
    let covey_entry = covey_group_find(covey_board, covey_source_id)?
        .covey_group_path
        .remove(covey_item_index);
    let covey_target = covey_group_find(covey_board, covey_target_id)?;
    if !covey_target.covey_group_path.iter().any(covey_key_match) {
        let covey_target_slot = covey_index.min(covey_target.covey_group_path.len());
        covey_target
            .covey_group_path
            .insert(covey_target_slot, covey_entry);
    }
    Ok(true)
}

pub(super) fn covey_group_update(
    covey_board: &mut CoveyBoard,
    covey_group_id: [u8; 16],
    covey_name: &str,
) -> Result<bool, CoveyReason> {
    let covey_group = covey_group_find(covey_board, covey_group_id)?;
    if covey_group.covey_group_name == covey_name {
        return Ok(false);
    }
    covey_group.covey_group_name = String::from(covey_name);
    Ok(true)
}

pub(super) fn covey_group_delete(
    covey_board: &mut CoveyBoard,
    covey_group_id: [u8; 16],
) -> Result<bool, CoveyReason> {
    let covey_count = covey_board.covey_board_group.len();
    covey_board
        .covey_board_group
        .retain(|covey_group| covey_group.covey_group_id != covey_group_id);
    (covey_board.covey_board_group.len() != covey_count)
        .then_some(true)
        .ok_or(CoveyReason::CoveyReasonAbsence)
}

pub(super) fn covey_path_remove(
    covey_board: &mut CoveyBoard,
    covey_group_id: [u8; 16],
    covey_target_key: &str,
    covey_key_table: &BTreeMap<String, String>,
) -> Result<bool, CoveyReason> {
    let covey_group = covey_group_find(covey_board, covey_group_id)?;
    let covey_flag = covey_paths_filter(covey_group, covey_key_table, |covey_key| {
        covey_key == covey_target_key
    });
    Ok(covey_flag)
}

pub(super) fn covey_path_clear(
    covey_board: &mut CoveyBoard,
    covey_clear_keys: &BTreeSet<String>,
    covey_key_table: &BTreeMap<String, String>,
) -> bool {
    let mut covey_flag = false;
    for covey_group in &mut covey_board.covey_board_group {
        covey_flag |= covey_paths_filter(covey_group, covey_key_table, |covey_key| {
            covey_clear_keys.contains(covey_key)
        });
    }
    if covey_flag {
        covey_groups_clear(covey_board);
    }
    covey_flag
}

pub(super) fn covey_group_filter(
    covey_board: &CoveyBoard,
    covey_seal_keys: &BTreeSet<String>,
    covey_cohort_keys: Option<&BTreeSet<String>>,
    covey_key_table: &BTreeMap<String, String>,
) -> CoveyEvaluation {
    let mut covey_evaluation = CoveyEvaluation::default();
    for covey_group in &covey_board.covey_board_group {
        let covey_total = covey_group.covey_group_path.len();
        if covey_total == 0 {
            continue;
        }
        let mut covey_outside_flag = false;
        let mut covey_seal_count = 0;
        for covey_path in &covey_group.covey_group_path {
            let covey_key = covey_key_table.get(covey_path);
            if covey_cohort_keys.is_some_and(|covey_cohort| {
                !covey_key.is_some_and(|covey_value| covey_cohort.contains(covey_value))
            }) {
                covey_outside_flag = true;
                break;
            }
            if covey_key.is_some_and(|covey_value| covey_seal_keys.contains(covey_value)) {
                covey_seal_count += 1;
            }
        }
        if covey_outside_flag {
            continue;
        }
        if covey_seal_count > 0 {
            covey_evaluation.covey_evaluation_skip.push(CoveySkip {
                covey_skip_name: covey_group.covey_group_name.clone(),
                covey_skip_count: covey_seal_count,
                covey_skip_total: covey_total,
            });
            continue;
        }
        covey_evaluation
            .covey_evaluation_group
            .push(covey_group.clone());
    }
    covey_evaluation
}

fn covey_field_update<Value: PartialEq>(covey_slot: &mut Value, covey_value: Value) -> bool {
    let covey_flag = *covey_slot != covey_value;
    *covey_slot = covey_value;
    covey_flag
}

fn covey_group_find(
    covey_board: &mut CoveyBoard,
    covey_group_id: [u8; 16],
) -> Result<&mut CoveyGroup, CoveyReason> {
    covey_board
        .covey_board_group
        .iter_mut()
        .find(|covey_group| covey_group.covey_group_id == covey_group_id)
        .ok_or(CoveyReason::CoveyReasonAbsence)
}

fn covey_paths_filter(
    covey_group: &mut CoveyGroup,
    covey_key_table: &BTreeMap<String, String>,
    covey_criterion: impl Fn(&str) -> bool,
) -> bool {
    let covey_count = covey_group.covey_group_path.len();
    covey_group.covey_group_path.retain(|covey_path| {
        covey_key_table
            .get(covey_path)
            .is_none_or(|covey_key| !covey_criterion(covey_key))
    });
    covey_group.covey_group_path.len() != covey_count
}

fn covey_groups_clear(covey_board: &mut CoveyBoard) {
    covey_board
        .covey_board_group
        .retain(|covey_group| !covey_group.covey_group_path.is_empty());
}

pub(super) fn covey_plan_read(covey_session: &CoveySession, covey_tab: [u8; 16]) -> CoveyPlan {
    covey_session
        .covey_board_table
        .get(&covey_tab)
        .map_or_else(CoveyPlan::default, |covey_board| CoveyPlan {
            covey_plan_mode: covey_board.covey_board_mode,
            covey_plan_criterion: covey_board.covey_board_criterion,
            covey_plan_naming: covey_board.covey_board_naming,
        })
}

pub(super) fn covey_plan_write(
    covey_session: &mut CoveySession,
    covey_tab: [u8; 16],
    covey_plan: CoveyPlan,
) {
    let covey_board = covey_session
        .covey_board_table
        .entry(covey_tab)
        .or_default();
    covey_board.covey_board_mode = covey_plan.covey_plan_mode;
    covey_board.covey_board_criterion = covey_plan.covey_plan_criterion;
    covey_board.covey_board_naming = covey_plan.covey_plan_naming;
    covey_session.covey_stamp_table.remove(&covey_tab);
}
