use alloc::{sync::Arc, vec::Vec};
use core::sync::atomic::Ordering;

use cadroue_application::marshal::contract::MarshalToken;
use cadroue_application::preference::contract::PreferenceSnapshot;
use cadroue_application::supply::ApplicationSupply;

use crate::foreman::contract::{
    ForemanBoard, ForemanCaution, ForemanFault, ForemanSnapshot, ForemanSummary,
};

use super::course::ForemanBoardOrder;
use super::view::foreman_board_build;

const FOREMAN_BACKGROUND_IDENTIFIER: [u8; 16] = [
    0x42, 0x47, 0x57, 0x4F, 0x52, 0x4B, 0x4C, 0x49, 0x53, 0x54, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01,
];

pub struct ForemanSession {
    pub(super) foreman_task_list: Vec<super::dispatch::ForemanTask>,
    pub(super) foreman_wake: super::ForemanWakePort,
    pub(super) foreman_stations: Vec<ForemanStationEntry>,
    pub(super) foreman_summary: ForemanSummary,
    pub(super) foreman_snapshots: Vec<ForemanSnapshot>,
    pub(super) foreman_serial: u64,
    pub(super) foreman_supply: Arc<ApplicationSupply>,
    pub(super) foreman_option: PreferenceSnapshot,
    pub(super) foreman_notice_flag: bool,
}

#[must_use]
pub struct ForemanDrain {
    pub(super) foreman_drain_supply: Arc<ApplicationSupply>,
    pub(super) foreman_drain_list: Vec<MarshalToken>,
}

pub(super) struct ForemanCancelHold {
    pub(super) foreman_cancel_stamp: u64,
    pub(super) foreman_cancel_token: Option<u64>,
    pub(super) foreman_cancel_items: Vec<[u8; 16]>,
}

pub(super) struct ForemanStationEntry {
    pub(super) foreman_entry_id: [u8; 16],
    pub(super) foreman_entry_tab: Option<[u8; 16]>,
    pub(super) foreman_entry_runner: [u8; 16],
    pub(super) foreman_entry_auto: bool,
    pub(super) foreman_entry_respite: bool,
    pub(super) foreman_entry_running: bool,
    pub(super) foreman_entry_item: Option<[u8; 16]>,
    pub(super) foreman_entry_fault: Option<ForemanFault>,
    pub(super) foreman_entry_caution: Option<ForemanCaution>,
    pub(super) foreman_entry_hold: Option<ForemanCancelHold>,
    pub(super) foreman_entry_token: Option<u64>,
}

pub(super) fn foreman_create(
    foreman_option: PreferenceSnapshot,
    foreman_summary: ForemanSummary,
    foreman_supply: Arc<ApplicationSupply>,
    foreman_wake: super::ForemanWakePort,
) -> ForemanSession {
    let foreman_auto = foreman_option.preference_auto_activity;
    ForemanSession {
        foreman_task_list: Vec::new(),
        foreman_wake,
        foreman_stations: alloc::vec![foreman_fallback_create(foreman_auto)],
        foreman_summary,
        foreman_snapshots: Vec::new(),
        foreman_serial: 0,
        foreman_supply,
        foreman_option,
        foreman_notice_flag: false,
    }
}

pub(super) fn foreman_token_create(foreman_session: &mut ForemanSession) -> u64 {
    foreman_session.foreman_serial = foreman_session.foreman_serial.wrapping_add(1).max(1);
    foreman_session.foreman_serial
}

fn foreman_entry_create(
    foreman_entry_id: [u8; 16],
    foreman_entry_tab: Option<[u8; 16]>,
    foreman_entry_runner: [u8; 16],
    foreman_entry_auto: bool,
) -> ForemanStationEntry {
    ForemanStationEntry {
        foreman_entry_id,
        foreman_entry_tab,
        foreman_entry_runner,
        foreman_entry_auto,
        foreman_entry_respite: false,
        foreman_entry_running: false,
        foreman_entry_item: None,
        foreman_entry_fault: None,
        foreman_entry_caution: None,
        foreman_entry_hold: None,
        foreman_entry_token: None,
    }
}

fn foreman_fallback_create(foreman_auto: bool) -> ForemanStationEntry {
    foreman_entry_create(
        FOREMAN_BACKGROUND_IDENTIFIER,
        None,
        FOREMAN_BACKGROUND_IDENTIFIER,
        foreman_auto,
    )
}

fn foreman_entry_check(foreman_entry: &ForemanStationEntry) -> bool {
    foreman_entry.foreman_entry_running
        || foreman_entry.foreman_entry_respite
        || foreman_entry.foreman_entry_token.is_some()
}

pub(super) fn foreman_entry_clear(foreman_entry: &mut ForemanStationEntry) {
    foreman_entry.foreman_entry_auto = false;
    foreman_entry.foreman_entry_running = false;
    foreman_entry.foreman_entry_respite = false;
    foreman_entry.foreman_entry_caution = None;
    foreman_entry.foreman_entry_hold = None;
}

pub(super) fn foreman_position_find(
    foreman_session: &ForemanSession,
    foreman_station: [u8; 16],
) -> Option<usize> {
    foreman_session
        .foreman_stations
        .iter()
        .position(|foreman_entry| foreman_entry.foreman_entry_id == foreman_station)
}

pub(super) fn foreman_station_find(
    foreman_session: &ForemanSession,
    foreman_station: [u8; 16],
) -> Option<&ForemanStationEntry> {
    foreman_session
        .foreman_stations
        .iter()
        .find(|foreman_entry| foreman_entry.foreman_entry_id == foreman_station)
}

pub(super) fn foreman_station_select(
    foreman_session: &mut ForemanSession,
    foreman_station: [u8; 16],
) -> Option<&mut ForemanStationEntry> {
    foreman_session
        .foreman_stations
        .iter_mut()
        .find(|foreman_entry| foreman_entry.foreman_entry_id == foreman_station)
}

pub(super) fn foreman_attach_apply(
    foreman_session: &mut ForemanSession,
    foreman_station: [u8; 16],
    foreman_tab: [u8; 16],
    foreman_runner: [u8; 16],
    foreman_auto: bool,
) -> ForemanBoard {
    if let Some(foreman_entry) = foreman_session
        .foreman_stations
        .iter_mut()
        .find(|foreman_entry| {
            foreman_entry.foreman_entry_id == foreman_station
                || foreman_entry.foreman_entry_tab == Some(foreman_tab)
        })
    {
        foreman_entry.foreman_entry_tab = Some(foreman_tab);
    } else if let [foreman_fallback] = foreman_session.foreman_stations.as_mut_slice()
        && foreman_fallback.foreman_entry_tab.is_none()
    {
        foreman_fallback.foreman_entry_id = foreman_station;
        foreman_fallback.foreman_entry_tab = Some(foreman_tab);
    } else {
        foreman_session.foreman_stations.push(foreman_entry_create(
            foreman_station,
            Some(foreman_tab),
            foreman_runner,
            foreman_auto,
        ));
    }
    foreman_notice_send(foreman_session);
    foreman_board_build(foreman_session)
}

pub(super) fn foreman_station_detach(
    foreman_session: &mut ForemanSession,
    foreman_station: [u8; 16],
    foreman_auto: bool,
) -> Option<u64> {
    let foreman_index = foreman_position_find(foreman_session, foreman_station)?;
    let mut foreman_entry = foreman_session.foreman_stations.remove(foreman_index);
    if let Some(foreman_item) = foreman_entry.foreman_entry_item.take() {
        foreman_snapshot_remove(foreman_session, foreman_item);
    }
    let foreman_token = foreman_entry.foreman_entry_token.take();
    if foreman_session.foreman_stations.is_empty() {
        foreman_session
            .foreman_stations
            .push(foreman_fallback_create(foreman_auto));
    }
    foreman_token
}

pub(super) fn foreman_detach_finish(
    foreman_session: &mut ForemanSession,
    _foreman_station: [u8; 16],
) -> ForemanBoard {
    foreman_notice_send(foreman_session);
    foreman_board_build(foreman_session)
}

pub(super) fn foreman_runner_read(
    foreman_session: &ForemanSession,
    foreman_tab: [u8; 16],
) -> Option<[u8; 16]> {
    foreman_session
        .foreman_stations
        .iter()
        .find(|foreman_entry| foreman_entry.foreman_entry_tab == Some(foreman_tab))
        .map(|foreman_entry| foreman_entry.foreman_entry_runner)
}

pub(super) fn foreman_tab_check(foreman_session: &ForemanSession, foreman_tab: [u8; 16]) -> bool {
    foreman_session
        .foreman_stations
        .iter()
        .find(|foreman_entry| foreman_entry.foreman_entry_tab == Some(foreman_tab))
        .is_some_and(foreman_entry_check)
}

pub(super) fn foreman_busy_check(foreman_session: &ForemanSession) -> bool {
    foreman_session
        .foreman_stations
        .iter()
        .any(foreman_entry_check)
}

pub(super) fn foreman_snapshot_find(
    foreman_session: &ForemanSession,
    foreman_work: [u8; 16],
) -> Option<&ForemanSnapshot> {
    foreman_session
        .foreman_snapshots
        .iter()
        .find(|foreman_snapshot| foreman_snapshot.foreman_snapshot_work == foreman_work)
}

pub(super) fn foreman_snapshot_set(
    foreman_session: &mut ForemanSession,
    foreman_snapshot: ForemanSnapshot,
) {
    if let Some(foreman_entry) =
        foreman_session
            .foreman_snapshots
            .iter_mut()
            .find(|foreman_entry| {
                foreman_entry.foreman_snapshot_work == foreman_snapshot.foreman_snapshot_work
            })
    {
        *foreman_entry = foreman_snapshot;
    } else {
        foreman_session.foreman_snapshots.push(foreman_snapshot);
    }
}

pub(super) fn foreman_snapshot_remove(
    foreman_session: &mut ForemanSession,
    foreman_work: [u8; 16],
) {
    foreman_session
        .foreman_snapshots
        .retain(|foreman_entry| foreman_entry.foreman_snapshot_work != foreman_work);
}

pub(super) fn foreman_drain_remove(foreman_session: &mut ForemanSession) -> Vec<u64> {
    let mut foreman_tokens = Vec::new();
    for foreman_entry in &mut foreman_session.foreman_stations {
        foreman_entry_clear(foreman_entry);
        foreman_entry.foreman_entry_item = None;
        if let Some(foreman_token) = foreman_entry.foreman_entry_token.take() {
            foreman_tokens.push(foreman_token);
        }
    }
    foreman_session.foreman_snapshots.clear();
    foreman_tokens
}

pub(super) fn foreman_drain_prepare(foreman_session: &mut ForemanSession) -> ForemanDrain {
    let _ = foreman_drain_remove(foreman_session);
    ForemanDrain {
        foreman_drain_supply: Arc::clone(&foreman_session.foreman_supply),
        foreman_drain_list: foreman_session
            .foreman_task_list
            .drain(..)
            .map(|foreman_task| {
                foreman_task
                    .foreman_task_halt
                    .store(true, Ordering::Release);
                foreman_task.foreman_task_token
            })
            .collect(),
    }
}

pub(super) fn foreman_option_update(
    foreman_snapshot: &mut PreferenceSnapshot,
    foreman_order: &ForemanBoardOrder,
) -> bool {
    match foreman_order {
        ForemanBoardOrder::ForemanBoardAutomation(foreman_flag) => {
            foreman_snapshot.preference_auto_activity = *foreman_flag;
            true
        }
        ForemanBoardOrder::ForemanBoardSharing(foreman_flag) => {
            foreman_snapshot.preference_list_sharing = *foreman_flag;
            true
        }
        _ => false,
    }
}

pub(super) fn foreman_notice_send(foreman_session: &mut ForemanSession) {
    foreman_session.foreman_notice_flag = true;
}

pub(super) fn foreman_board_record(
    foreman_session: &mut ForemanSession,
    _foreman_station: Option<[u8; 16]>,
) {
    foreman_notice_send(foreman_session);
}

pub(super) fn foreman_notices_remove(foreman_session: &mut ForemanSession) -> bool {
    core::mem::take(&mut foreman_session.foreman_notice_flag)
}
