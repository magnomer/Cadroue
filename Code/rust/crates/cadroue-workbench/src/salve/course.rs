use alloc::{string::String, vec::Vec};

use super::contract::{
    SalveEditReply, SalveFinding, SalveNotice, SalvePlan, SalveRefusal, SalveSourceReply,
    SalveTarget,
};
use super::plan::SalveTrace;
use super::session::{SalveOutcome, SalvePendingEntry, SalveSourceState, SalveTab};

pub(super) struct SalveView {
    pub(super) salve_view_guard: bool,
    pub(super) salve_view_presence: bool,
    pub(super) salve_view_scanning: bool,
    pub(super) salve_view_fraction: f64,
    pub(super) salve_view_result: SalveOutcome,
    pub(super) salve_view_intent: SalvePlan,
}

pub(super) fn salve_edit_build(
    salve_edit_target: Option<SalveTarget>,
    salve_edit_propagation: bool,
) -> SalveEditReply {
    SalveEditReply {
        salve_edit_notice: SalveNotice,
        salve_edit_target,
        salve_edit_propagation,
    }
}

pub(super) fn salve_blockage_check(salve_entry: &SalveTab) -> bool {
    salve_entry.salve_tab_guard
        || salve_entry.salve_tab_restriction
        || salve_entry.salve_tab_authority == Some(true)
}

pub(super) fn salve_reply_build() -> SalveSourceReply {
    SalveSourceReply {
        salve_source_notice: SalveNotice,
    }
}

pub(super) fn salve_path_read(salve_entry: &SalveTab) -> Option<String> {
    salve_entry
        .salve_tab_source
        .as_ref()
        .map(|(salve_path, _)| salve_key_read(salve_path))
}

pub(super) fn salve_presence_read(salve_entry: &SalveTab) -> Option<(&str, &SalvePlan)> {
    let (salve_path, _) = salve_entry.salve_tab_source.as_ref()?;
    Some((salve_path.as_str(), &salve_entry.salve_tab_intent))
}

pub(super) fn salve_key_read(salve_path: &str) -> String {
    salve_path.trim().to_ascii_lowercase()
}

pub(super) fn salve_path_match(salve_entry: &SalveTab, salve_path: &str) -> bool {
    let salve_key = salve_key_read(salve_path);
    if !salve_entry.salve_tab_paths.is_empty() {
        return salve_entry
            .salve_tab_paths
            .iter()
            .any(|salve_item| salve_key_read(salve_item) == salve_key);
    }
    salve_entry
        .salve_tab_source
        .as_ref()
        .is_some_and(|(salve_current, _)| salve_key_read(salve_current) == salve_key)
}

fn salve_active_check(salve_entry: &SalveTab, salve_key: &str) -> bool {
    let salve_running = salve_entry
        .salve_tab_work
        .as_ref()
        .is_some_and(|salve_work| salve_key_read(&salve_work.salve_active_path) == salve_key);
    salve_running
        || salve_entry
            .salve_tab_orders
            .iter()
            .any(|salve_order| salve_key_read(&salve_order.salve_entry_path) == salve_key)
}

pub(super) fn salve_result_build(salve_items: Vec<SalveFinding>) -> SalveOutcome {
    if salve_items.is_empty() {
        SalveOutcome::SalveCleanState
    } else {
        SalveOutcome::SalveDefectState(salve_items)
    }
}

pub(super) fn salve_result_set(
    salve_entry: &mut SalveTab,
    salve_path: &str,
    salve_result: SalveOutcome,
) {
    let salve_key = salve_key_read(salve_path);
    salve_entry.salve_tab_results.insert(
        salve_key,
        SalveSourceState {
            salve_state_result: salve_result,
            salve_state_backup: None,
        },
    );
}

pub(super) fn salve_result_clear(salve_entry: &mut SalveTab, salve_path: &str) {
    let salve_key = salve_key_read(salve_path);
    salve_entry.salve_tab_results.remove(&salve_key);
    salve_entry.salve_tab_fractions.remove(&salve_key);
}

fn salve_scanning_set(salve_entry: &mut SalveTab, salve_path: &str) {
    let salve_key = salve_key_read(salve_path);
    let salve_backup = salve_entry
        .salve_tab_results
        .get(&salve_key)
        .and_then(|salve_state| match &salve_state.salve_state_result {
            SalveOutcome::SalveScanningState => salve_state.salve_state_backup.clone(),
            SalveOutcome::SalveUncheckedState => None,
            salve_item => Some(salve_item.clone()),
        });
    salve_entry.salve_tab_results.insert(
        salve_key.clone(),
        SalveSourceState {
            salve_state_result: SalveOutcome::SalveScanningState,
            salve_state_backup: salve_backup,
        },
    );
    salve_entry.salve_tab_fractions.insert(salve_key, 0.0);
}

pub(super) fn salve_backup_restore(salve_entry: &mut SalveTab, salve_path: &str) {
    let salve_key = salve_key_read(salve_path);
    salve_entry.salve_tab_fractions.remove(&salve_key);
    let salve_backup = salve_entry
        .salve_tab_results
        .get(&salve_key)
        .and_then(|salve_state| salve_state.salve_state_backup.clone());
    match salve_backup {
        Some(salve_result) => {
            salve_entry.salve_tab_results.insert(
                salve_key,
                SalveSourceState {
                    salve_state_result: salve_result,
                    salve_state_backup: None,
                },
            );
        }
        None => {
            salve_entry.salve_tab_results.remove(&salve_key);
        }
    }
}

fn salve_sources_clear(salve_entry: &mut SalveTab, salve_keys: &[String]) -> bool {
    salve_entry
        .salve_tab_paths
        .retain(|salve_path| !salve_keys.contains(&salve_key_read(salve_path)));
    for salve_key in salve_keys {
        salve_entry.salve_tab_results.remove(salve_key);
        salve_entry.salve_tab_fractions.remove(salve_key);
    }
    salve_entry
        .salve_tab_orders
        .retain(|salve_order| !salve_keys.contains(&salve_key_read(&salve_order.salve_entry_path)));
    if salve_entry
        .salve_tab_source
        .as_ref()
        .is_some_and(|(salve_path, _)| salve_keys.contains(&salve_key_read(salve_path)))
    {
        salve_entry.salve_tab_source = None;
        salve_entry.salve_tab_restriction = false;
        salve_entry.salve_tab_authority = None;
    }
    super::work::salve_removal_reset(salve_entry, salve_entry.salve_tab_source.is_none());
    salve_entry
        .salve_tab_work
        .as_ref()
        .is_some_and(|salve_work| {
            salve_keys.contains(&salve_key_read(&salve_work.salve_active_path))
        })
}

pub(super) fn salve_source_clear(salve_entry: &mut SalveTab, salve_key: &str) -> bool {
    salve_result_clear(salve_entry, salve_key);
    salve_entry
        .salve_tab_orders
        .retain(|salve_order| salve_key_read(&salve_order.salve_entry_path) != salve_key);
    salve_entry
        .salve_tab_work
        .as_ref()
        .is_some_and(|salve_work| salve_key_read(&salve_work.salve_active_path) == salve_key)
}

pub(super) fn salve_view_build(salve_entry: Option<&SalveTab>) -> SalveView {
    let Some(salve_tab) = salve_entry else {
        return SalveView {
            salve_view_guard: false,
            salve_view_presence: false,
            salve_view_scanning: false,
            salve_view_fraction: 0.0,
            salve_view_result: SalveOutcome::SalveUncheckedState,
            salve_view_intent: Default::default(),
        };
    };
    let Some((salve_path, salve_intent)) = salve_presence_read(salve_tab) else {
        return SalveView {
            salve_view_guard: salve_tab.salve_tab_guard || salve_tab.salve_tab_restriction,
            salve_view_presence: false,
            salve_view_scanning: false,
            salve_view_fraction: 0.0,
            salve_view_result: SalveOutcome::SalveUncheckedState,
            salve_view_intent: salve_tab.salve_tab_intent.clone(),
        };
    };
    let salve_key = salve_key_read(salve_path);
    let salve_scanning = salve_active_check(salve_tab, &salve_key);
    let salve_fraction = salve_tab
        .salve_tab_fractions
        .get(&salve_key)
        .copied()
        .unwrap_or(0.0);
    let salve_result = if salve_scanning {
        SalveOutcome::SalveScanningState
    } else {
        salve_tab
            .salve_tab_results
            .get(&salve_key)
            .map(|salve_state| salve_state.salve_state_result.clone())
            .unwrap_or(SalveOutcome::SalveUncheckedState)
    };
    SalveView {
        salve_view_guard: salve_blockage_check(salve_tab),
        salve_view_presence: true,
        salve_view_scanning: salve_scanning,
        salve_view_fraction: salve_fraction,
        salve_view_result: salve_result,
        salve_view_intent: salve_intent.clone(),
    }
}

pub(super) fn salve_milliseconds_read(salve_duration: f64) -> u64 {
    if salve_duration > 0.0 && salve_duration.is_finite() {
        (salve_duration * 1_000.0) as u64
    } else {
        0
    }
}

fn salve_lookup_check(salve_entry: &SalveTab, salve_path: &str) -> bool {
    let salve_key = salve_key_read(salve_path);
    !salve_active_check(salve_entry, &salve_key)
        && !salve_entry.salve_tab_results.contains_key(&salve_key)
}

pub(super) fn salve_lookup_seek(salve_entry: &SalveTab) -> Option<(String, f64)> {
    let (salve_path, salve_duration) = salve_entry.salve_tab_source.as_ref()?;
    salve_lookup_check(salve_entry, salve_path).then(|| (salve_path.clone(), *salve_duration))
}

pub(super) fn salve_serial_check(salve_entry: &SalveTab, salve_serial: u64) -> bool {
    salve_entry
        .salve_tab_work
        .as_ref()
        .map(|salve_work| salve_work.salve_active_serial)
        == Some(salve_serial)
}

pub(super) fn salve_work_clear(salve_entry: &mut SalveTab, salve_path: &str) {
    salve_entry.salve_tab_work = None;
    salve_entry
        .salve_tab_fractions
        .remove(&salve_key_read(salve_path));
}

pub(super) fn salve_order_add(salve_entry: &mut SalveTab) -> Result<bool, SalveRefusal> {
    if salve_blockage_check(salve_entry) {
        return Err(SalveRefusal::SalveRefusalBlockage);
    }
    let Some((salve_path, salve_duration)) = salve_entry.salve_tab_source.clone() else {
        return Err(SalveRefusal::SalveUnloadedRefusal);
    };
    if salve_active_check(salve_entry, &salve_key_read(&salve_path)) {
        return Ok(false);
    }
    salve_scanning_set(salve_entry, &salve_path);
    salve_entry.salve_tab_orders.push_back(SalvePendingEntry {
        salve_entry_path: salve_path,
        salve_entry_duration: salve_duration,
        salve_entry_force: true,
    });
    Ok(true)
}

pub(super) fn salve_remove_apply(
    salve_entry: &mut SalveTab,
    salve_removed_paths: &[String],
    salve_remaining_paths: Option<Vec<String>>,
) -> (bool, bool, bool) {
    let salve_clear_flag = salve_removed_paths.is_empty()
        && salve_remaining_paths
            .as_ref()
            .is_some_and(|salve_list| salve_list.is_empty());
    if let Some(salve_list) = salve_remaining_paths {
        salve_entry.salve_tab_paths = salve_list;
    }
    if salve_clear_flag {
        salve_tab_clear(salve_entry);
        return (true, true, false);
    }
    let salve_keys: Vec<String> = salve_removed_paths
        .iter()
        .map(|salve_path| salve_key_read(salve_path))
        .collect();
    if salve_keys.is_empty() {
        return (false, false, false);
    }
    let salve_stop_flag = salve_sources_clear(salve_entry, &salve_keys);
    (true, salve_stop_flag, salve_stop_flag)
}

fn salve_tab_clear(salve_entry: &mut SalveTab) {
    salve_entry.salve_tab_serial = salve_entry.salve_tab_serial.saturating_add(1);
    salve_entry.salve_tab_orders.clear();
    salve_entry.salve_tab_results.clear();
    salve_entry.salve_tab_fractions.clear();
    salve_entry.salve_tab_source = None;
    salve_entry.salve_tab_restriction = false;
    salve_entry.salve_tab_authority = None;
    super::work::salve_removal_reset(salve_entry, true);
}

pub(super) fn salve_findings_apply(
    salve_entry: &mut SalveTab,
    salve_path: &str,
    salve_name: &str,
    salve_findings: Vec<SalveFinding>,
    salve_storage_flag: bool,
) -> Option<SalveTrace> {
    if !salve_path_match(salve_entry, salve_path) {
        return None;
    }
    let salve_count = salve_findings.len();
    salve_result_set(salve_entry, salve_path, salve_result_build(salve_findings));
    Some(super::plan::salve_success_format(
        salve_name,
        salve_count,
        salve_storage_flag,
    ))
}

pub(super) fn salve_cancel_check(salve_entry: &mut SalveTab, salve_path: &str) -> (bool, bool) {
    let salve_key = salve_key_read(salve_path);
    let salve_running_flag = salve_entry
        .salve_tab_work
        .as_ref()
        .is_some_and(|salve_work| salve_key_read(&salve_work.salve_active_path) == salve_key);
    if salve_running_flag {
        return (true, true);
    }
    let salve_count = salve_entry.salve_tab_orders.len();
    salve_entry
        .salve_tab_orders
        .retain(|salve_order| salve_key_read(&salve_order.salve_entry_path) != salve_key);
    if salve_entry.salve_tab_orders.len() != salve_count {
        salve_backup_restore(salve_entry, salve_path);
        return (false, true);
    }
    (false, false)
}
