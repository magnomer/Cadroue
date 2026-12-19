use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    sync::Arc,
    vec::Vec,
};

use cadroue_application::marshal::contract::MarshalToken;
use cadroue_application::supply::ApplicationSupply;

use crate::footage::contract::{FootageObservation, FootagePresence};

use super::contract::{
    MilestoneDirection, MilestoneLanding, MilestoneNotice, MilestoneReading, MilestoneReport,
    MilestoneSeal, MilestoneSource, MilestoneWake,
};
use super::course::{self, MilestoneOrder, MilestoneSpanPlan, MilestoneTrace};

pub(super) fn milestone_source_build(
    milestone_path: String,
    footage_observation: &FootageObservation,
) -> MilestoneSource {
    MilestoneSource {
        milestone_source_path: milestone_path,
        milestone_source_duration: footage_observation
            .footage_observation_duration
            .unwrap_or(0),
        milestone_source_origin: footage_observation.footage_observation_origin,
        milestone_source_coding: footage_observation.footage_observation_coding.clone(),
        milestone_source_rate: footage_observation.footage_observation_rate,
        milestone_source_video: footage_observation.footage_observation_video
            == FootagePresence::FootagePresenceExistence,
    }
}

pub(super) fn milestone_level_check(milestone_level: &str) -> bool {
    !milestone_level.trim().is_empty()
        && !milestone_level.eq_ignore_ascii_case("off")
        && !milestone_level.eq_ignore_ascii_case("none")
}

#[derive(Default)]
pub(super) struct MilestoneState {
    pub(super) milestone_state_duration: u128,
    pub(super) milestone_state_prediction: bool,
    pub(super) milestone_state_anchors: BTreeSet<u64>,
    pub(super) milestone_state_coverage: BTreeSet<u32>,
    pub(super) milestone_state_attempts: BTreeMap<u32, u8>,
    pub(super) milestone_state_abandonments: BTreeSet<u32>,
    pub(super) milestone_anchor_snapshot: usize,
    pub(super) milestone_coverage_snapshot: usize,
    pub(super) milestone_state_packets: u64,
    pub(super) milestone_state_keyframes: u64,
}

#[must_use]
pub struct MilestoneDrain {
    pub(super) milestone_drain_supply: Arc<ApplicationSupply>,
    pub(super) milestone_drain_tokens: Vec<MarshalToken>,
}

#[derive(Default)]
pub(super) struct MilestoneTab {
    pub(super) milestone_tab_source: Option<MilestoneSource>,
    pub(super) milestone_tab_seal: Option<MilestoneSeal>,
    pub(super) milestone_tab_state: Option<MilestoneState>,
    pub(super) milestone_tab_cursor: u128,
    pub(super) milestone_tab_direction: Option<MilestoneDirection>,
    pub(super) milestone_tab_serial: u64,
    pub(super) milestone_tab_stamp: u64,
    pub(super) milestone_tab_work: Option<MarshalToken>,
    pub(super) milestone_tab_writer: Option<MarshalToken>,
    pub(super) milestone_writer_snapshot: Option<(usize, usize)>,
    pub(super) milestone_tab_readiness: bool,
}

pub struct MilestoneSession {
    pub(super) milestone_supply: Arc<ApplicationSupply>,
    pub(super) milestone_wake: Option<MilestoneWake>,
    pub(super) milestone_tabs: BTreeMap<[u8; 16], MilestoneTab>,
}

pub(super) fn milestone_state_create(
    milestone_duration: u128,
    milestone_prediction: bool,
) -> MilestoneState {
    MilestoneState {
        milestone_state_duration: milestone_duration,
        milestone_state_prediction: milestone_prediction,
        ..MilestoneState::default()
    }
}

pub(super) fn milestone_tab_seek(
    milestone_session: &mut MilestoneSession,
    milestone_tab: [u8; 16],
) -> &mut MilestoneTab {
    milestone_session
        .milestone_tabs
        .entry(milestone_tab)
        .or_default()
}

pub(super) fn milestone_save_read(milestone_order: &MilestoneOrder) -> Option<(usize, usize)> {
    match milestone_order {
        MilestoneOrder::MilestoneSaveOrder {
            milestone_order_bundle,
            ..
        } => Some((
            milestone_order_bundle.milestone_bundle_anchors.len(),
            milestone_order_bundle.milestone_bundle_spans.len(),
        )),
        _ => None,
    }
}

pub(super) fn milestone_writer_set(
    milestone_entry: &mut MilestoneTab,
    milestone_work: Option<MarshalToken>,
    milestone_counts: Option<(usize, usize)>,
) {
    milestone_entry.milestone_writer_snapshot = milestone_work.as_ref().and(milestone_counts);
    milestone_entry.milestone_tab_writer = milestone_work;
}

pub(super) fn milestone_writer_clear(
    milestone_session: &mut MilestoneSession,
    milestone_tab: [u8; 16],
    milestone_serial: u64,
    milestone_success: bool,
) {
    if let Some(milestone_entry) = milestone_session.milestone_tabs.get_mut(&milestone_tab)
        && milestone_entry.milestone_tab_serial == milestone_serial
    {
        milestone_entry.milestone_tab_writer = None;
        let milestone_snapshot = milestone_entry.milestone_writer_snapshot.take();
        if milestone_success
            && let (Some((milestone_anchors, milestone_coverage)), Some(milestone_state)) = (
                milestone_snapshot,
                milestone_entry.milestone_tab_state.as_mut(),
            )
        {
            milestone_state.milestone_anchor_snapshot = milestone_anchors;
            milestone_state.milestone_coverage_snapshot = milestone_coverage;
        }
    }
}

pub(super) fn milestone_attempts_clear(milestone_entry: &mut MilestoneTab) {
    if let Some(milestone_state) = milestone_entry.milestone_tab_state.as_mut() {
        milestone_state.milestone_state_attempts.clear();
    }
}

pub(super) fn milestone_entry_check<'session>(
    milestone_session: &'session mut MilestoneSession,
    milestone_tab: [u8; 16],
    milestone_serial: u64,
) -> Option<&'session mut MilestoneTab> {
    let milestone_entry = milestone_session.milestone_tabs.get_mut(&milestone_tab)?;
    if milestone_entry.milestone_tab_serial != milestone_serial {
        return None;
    }
    milestone_entry.milestone_tab_work = None;
    Some(milestone_entry)
}

pub(super) fn milestone_tab_stop(milestone_entry: &mut MilestoneTab) -> Vec<MarshalToken> {
    let mut milestone_tokens = Vec::new();
    milestone_tokens.extend(milestone_entry.milestone_tab_work.take());
    milestone_tokens.extend(milestone_entry.milestone_tab_writer.take());
    milestone_entry.milestone_writer_snapshot = None;
    milestone_tokens
}

pub(super) fn milestone_tab_reset(
    milestone_session: &mut MilestoneSession,
    milestone_tab: [u8; 16],
) -> Option<(Vec<MarshalToken>, MilestoneNotice)> {
    let milestone_entry = milestone_session.milestone_tabs.get_mut(&milestone_tab)?;
    let milestone_tokens = milestone_tab_stop(milestone_entry);
    milestone_tab_clear(milestone_entry);
    let milestone_notice = course::milestone_notice_create(milestone_entry);
    Some((milestone_tokens, milestone_notice))
}

pub(super) fn milestone_tab_delete(
    milestone_session: &mut MilestoneSession,
    milestone_tab: [u8; 16],
) -> Vec<MarshalToken> {
    milestone_session
        .milestone_tabs
        .remove(&milestone_tab)
        .map(|mut milestone_entry| milestone_tab_stop(&mut milestone_entry))
        .unwrap_or_default()
}

pub(super) fn milestone_bounds_read(
    milestone_session: &MilestoneSession,
    milestone_tab: [u8; 16],
    milestone_bounds: (u128, u128),
    milestone_entirety: bool,
) -> Option<MilestoneReading> {
    let milestone_state = milestone_session
        .milestone_tabs
        .get(&milestone_tab)?
        .milestone_tab_state
        .as_ref()?;
    Some(super::index::milestone_bounds_read(
        milestone_state,
        milestone_bounds,
        milestone_entirety,
    ))
}

pub(super) fn milestone_move_apply(
    milestone_entry: &mut MilestoneTab,
    milestone_direction: MilestoneDirection,
) -> (MilestoneLanding, Option<MilestoneTrace>) {
    let Some(milestone_state) = milestone_entry.milestone_tab_state.as_ref() else {
        return (MilestoneLanding::MilestoneLandingAbsence, None);
    };
    let milestone_landing = super::index::milestone_move_resolve(
        milestone_state,
        milestone_entry.milestone_tab_cursor,
        milestone_direction,
    );
    let milestone_trace =
        course::milestone_landing_apply(milestone_entry, milestone_direction, milestone_landing);
    (milestone_landing, milestone_trace)
}

pub(super) struct MilestoneArrival {
    pub(super) milestone_arrival_trace: Option<MilestoneTrace>,
    pub(super) milestone_arrival_notice: Option<MilestoneTrace>,
    pub(super) milestone_arrival_order: Option<MilestoneOrder>,
}

pub(super) fn milestone_arrival_apply(
    milestone_entry: &mut MilestoneTab,
    milestone_report: MilestoneReport,
) -> Option<MilestoneArrival> {
    let mut milestone_arrival_order = None;
    let milestone_arrival_trace = match milestone_report {
        MilestoneReport::MilestoneSealNotice {
            milestone_notice_seal,
            milestone_notice_bundle,
        } => course::milestone_seal_apply(
            milestone_entry,
            milestone_notice_seal,
            milestone_notice_bundle,
        ),
        MilestoneReport::MilestoneSpanNotice {
            milestone_notice_index,
            milestone_notice_reply,
        } => match course::milestone_span_apply(
            milestone_entry,
            milestone_notice_index,
            milestone_notice_reply,
        ) {
            MilestoneSpanPlan::MilestoneSpanAbsence => return None,
            MilestoneSpanPlan::MilestoneSpanTrace(milestone_trace) => Some(milestone_trace),
            MilestoneSpanPlan::MilestoneSpanStorage(milestone_order) => {
                milestone_arrival_order = Some(milestone_order);
                None
            }
            MilestoneSpanPlan::MilestoneSpanCompletion => None,
        },
        MilestoneReport::MilestoneSaveNotice { .. } => return None,
    };
    let milestone_arrival_notice =
        if let Some(milestone_direction) = milestone_entry.milestone_tab_direction {
            let (_, milestone_trace) = milestone_move_apply(milestone_entry, milestone_direction);
            milestone_trace
        } else {
            None
        };
    Some(MilestoneArrival {
        milestone_arrival_trace,
        milestone_arrival_notice,
        milestone_arrival_order,
    })
}

pub(super) fn milestone_tab_clear(milestone_entry: &mut MilestoneTab) {
    milestone_entry.milestone_tab_serial = milestone_entry.milestone_tab_serial.saturating_add(1);
    milestone_entry.milestone_tab_source = None;
    milestone_entry.milestone_tab_seal = None;
    milestone_entry.milestone_tab_state = None;
    milestone_entry.milestone_tab_direction = None;
    milestone_entry.milestone_tab_readiness = false;
    milestone_entry.milestone_writer_snapshot = None;
}

pub(super) fn milestone_drain_read(milestone_session: &mut MilestoneSession) -> Vec<MarshalToken> {
    let milestone_tokens: Vec<MarshalToken> = milestone_session
        .milestone_tabs
        .values_mut()
        .flat_map(milestone_tab_stop)
        .collect();
    milestone_session.milestone_tabs.clear();
    milestone_tokens
}
