use alloc::{
    collections::{BTreeMap, VecDeque},
    string::String,
    sync::Arc,
    vec::Vec,
};
use cadroue_application::marshal::contract::MarshalToken;
use core::sync::atomic::{AtomicBool, Ordering};

use cadroue_application::supply::ApplicationSupply;

use super::contract::{SalveAdmission, SalveFinding, SalvePlan, SalveWakePort};
use super::{course, work};

#[derive(Clone)]
pub(super) struct SalveSeal {
    pub(super) salve_seal_path: String,
    pub(super) salve_seal_size: u64,
    pub(super) salve_seal_stamp: i64,
    pub(super) salve_seal_duration: u64,
}

#[derive(Clone)]
pub(super) enum SalveOutcome {
    SalveUncheckedState,
    SalveScanningState,
    SalveCleanState,
    SalveDefectState(Vec<SalveFinding>),
    SalveFailureState(String),
}

pub struct SalveSession {
    pub(super) salve_supply: Arc<ApplicationSupply>,
    pub(super) salve_wake: SalveWakePort,
    pub(super) salve_tabs: BTreeMap<[u8; 16], SalveTab>,
    pub(super) salve_barriers: Vec<MarshalToken>,
}

pub(super) struct SalveSourceState {
    pub(super) salve_state_result: SalveOutcome,
    pub(super) salve_state_backup: Option<SalveOutcome>,
}

pub(super) struct SalvePendingEntry {
    pub(super) salve_entry_path: String,
    pub(super) salve_entry_duration: f64,
    pub(super) salve_entry_force: bool,
}

pub(super) struct SalveActiveWork {
    pub(super) salve_active_serial: u64,
    pub(super) salve_active_token: MarshalToken,
    pub(super) salve_active_path: String,
    pub(super) salve_active_cancellation: Arc<AtomicBool>,
}

pub(super) struct SalveBinding {
    pub(super) salve_binding_opening: u64,
    pub(super) salve_binding_seal: SalveSeal,
}

#[derive(Default)]
pub(super) struct SalveTab {
    pub(super) salve_tab_source: Option<(String, f64)>,
    pub(super) salve_tab_guard: bool,
    pub(super) salve_tab_restriction: bool,
    pub(super) salve_tab_admission: Option<u64>,
    pub(super) salve_tab_binding: Option<SalveBinding>,
    pub(super) salve_tab_removal: Option<u64>,
    pub(super) salve_tab_authority: Option<bool>,
    pub(super) salve_tab_paths: Vec<String>,
    pub(super) salve_tab_results: BTreeMap<String, SalveSourceState>,
    pub(super) salve_tab_fractions: BTreeMap<String, f64>,
    pub(super) salve_tab_orders: VecDeque<SalvePendingEntry>,
    pub(super) salve_tab_work: Option<SalveActiveWork>,
    pub(super) salve_tab_barriers: Vec<MarshalToken>,
    pub(super) salve_tab_serial: u64,
    pub(super) salve_tab_intent: SalvePlan,
    pub(super) salve_tab_retention: SalvePlan,
}

#[must_use]
pub struct SalveDrain {
    pub(super) salve_drain_supply: Arc<ApplicationSupply>,
    pub(super) salve_drain_tokens: Vec<MarshalToken>,
}

pub(super) fn salve_board_create(
    salve_supply: Arc<ApplicationSupply>,
    salve_wake: SalveWakePort,
) -> SalveSession {
    SalveSession {
        salve_supply,
        salve_wake,
        salve_tabs: BTreeMap::new(),
        salve_barriers: Vec::new(),
    }
}

pub(super) fn salve_tab_seek(
    salve_session: &mut SalveSession,
    salve_tab: [u8; 16],
) -> &mut SalveTab {
    salve_session.salve_tabs.entry(salve_tab).or_default()
}

pub(super) fn salve_tab_read(
    salve_session: &SalveSession,
    salve_tab: [u8; 16],
) -> Option<&SalveTab> {
    salve_session.salve_tabs.get(&salve_tab)
}

pub(super) fn salve_binding_clear(salve_entry: &mut SalveTab) {
    salve_entry.salve_tab_binding = None;
    salve_entry.salve_tab_intent = salve_entry.salve_tab_retention.clone();
}

pub(super) fn salve_binding_set(
    salve_entry: &mut SalveTab,
    salve_opening: u64,
    salve_seal: SalveSeal,
    salve_intent: SalvePlan,
) {
    salve_entry.salve_tab_intent = salve_intent;
    salve_entry.salve_tab_binding = Some(SalveBinding {
        salve_binding_opening: salve_opening,
        salve_binding_seal: salve_seal,
    });
}

pub(super) fn salve_binding_read(salve_entry: &SalveTab) -> Option<&SalveBinding> {
    salve_entry.salve_tab_binding.as_ref()
}

fn salve_work_cancel(salve_entry: &mut SalveTab) {
    if let Some(salve_work) = salve_entry.salve_tab_work.take() {
        salve_work
            .salve_active_cancellation
            .store(true, Ordering::SeqCst);
        salve_entry
            .salve_tab_barriers
            .push(salve_work.salve_active_token);
    }
}

fn salve_work_reset(salve_entry: &mut SalveTab) {
    salve_work_cancel(salve_entry);
    salve_entry.salve_tab_serial = salve_entry.salve_tab_serial.saturating_add(1);
}

pub(super) fn salve_tab_delete(salve_session: &mut SalveSession, salve_tab: [u8; 16]) {
    if let Some(mut salve_entry) = salve_session.salve_tabs.remove(&salve_tab) {
        salve_work_cancel(&mut salve_entry);
        salve_session
            .salve_barriers
            .append(&mut salve_entry.salve_tab_barriers);
    }
}

pub(super) fn salve_remove_prepare(
    salve_session: &mut SalveSession,
    salve_tab: [u8; 16],
    salve_removed_paths: &[String],
    salve_remaining_paths: Option<Vec<String>>,
) -> Option<bool> {
    let salve_entry = salve_tab_seek(salve_session, salve_tab);
    let (salve_change_flag, salve_stop_flag, salve_start_flag) =
        course::salve_remove_apply(salve_entry, salve_removed_paths, salve_remaining_paths);
    if !salve_change_flag {
        return None;
    }
    if salve_stop_flag {
        salve_work_reset(salve_entry);
        return Some(salve_start_flag);
    }
    Some(false)
}

pub(super) fn salve_cancel_prepare(
    salve_session: &mut SalveSession,
    salve_tab: [u8; 16],
) -> Option<(bool, bool)> {
    let salve_entry = salve_session.salve_tabs.get_mut(&salve_tab)?;
    let (salve_path, _) = salve_entry.salve_tab_source.clone()?;
    let (salve_running_flag, salve_change_flag) =
        course::salve_cancel_check(salve_entry, &salve_path);
    if salve_running_flag {
        salve_work_reset(salve_entry);
        course::salve_backup_restore(salve_entry, &salve_path);
    }
    Some((salve_running_flag, salve_change_flag))
}

pub(super) fn salve_source_prepare(
    salve_entry: &mut SalveTab,
    salve_admission: Option<SalveAdmission>,
    salve_guard: Option<bool>,
    salve_paths: Option<Vec<String>>,
) -> (Option<SalveAdmission>, bool) {
    let (salve_opening, salve_stop_flag, salve_advance) =
        work::salve_source_update(salve_entry, salve_admission, salve_guard, salve_paths);
    if salve_stop_flag {
        salve_work_reset(salve_entry);
    }
    (salve_opening, salve_advance)
}

pub(super) fn salve_entry_check(
    salve_session: &mut SalveSession,
    salve_tab: [u8; 16],
    salve_serial: u64,
) -> Option<&mut SalveTab> {
    let salve_entry = salve_session.salve_tabs.get_mut(&salve_tab)?;
    course::salve_serial_check(salve_entry, salve_serial).then_some(salve_entry)
}

pub(super) fn salve_barriers_remove(salve_session: &mut SalveSession) -> Vec<MarshalToken> {
    let mut salve_barriers = core::mem::take(&mut salve_session.salve_barriers);
    for salve_entry in salve_session.salve_tabs.values_mut() {
        salve_entry.salve_tab_orders.clear();
        salve_work_cancel(salve_entry);
        salve_barriers.append(&mut salve_entry.salve_tab_barriers);
    }
    salve_session.salve_tabs.clear();
    salve_barriers
}
