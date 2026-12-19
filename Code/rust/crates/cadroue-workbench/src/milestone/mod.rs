pub mod contract;
mod conversion;
mod course;
mod index;
mod session;

use alloc::{collections::BTreeMap, string::String, sync::Arc};

use cadroue_application::marshal::contract::MarshalToken;
use cadroue_application::milestone::contract::MilestoneContract as _;
use cadroue_application::preference::contract::PreferenceContract as PreferenceSource;
use cadroue_application::supply::ApplicationSupply;
use cadroue_application::wayfinder::contract::{WayfinderBinary, WayfinderContract as _};

use crate::footage::contract::FootageObservation;
use crate::preference::PreferenceEntrance;
use crate::preference::contract::{PreferenceContract, PreferenceSession};

use self::contract::{
    MilestoneCause, MilestoneContract, MilestoneDirection, MilestoneLanding, MilestoneNotice,
    MilestoneReading, MilestoneReport, MilestoneSource, MilestoneWake,
};
use self::course::{MilestoneFollowPlan, MilestoneOrder, MilestoneTrace};

pub use self::session::{MilestoneDrain, MilestoneSession};

const MILESTONE_DRAIN_TIMEOUT: u64 = 5_000;

pub struct MilestoneEntrance;

impl MilestoneEntrance {
    pub fn milestone_create(
        &self,
        milestone_supply: Arc<ApplicationSupply>,
        milestone_wake: Option<MilestoneWake>,
    ) -> MilestoneSession {
        MilestoneSession {
            milestone_supply,
            milestone_wake,
            milestone_tabs: BTreeMap::new(),
        }
    }

    pub fn milestone_finish(
        &self,
        milestone_session: &mut MilestoneSession,
        milestone_tab: [u8; 16],
        milestone_serial: u64,
        milestone_report: MilestoneReport,
    ) -> Option<MilestoneNotice> {
        if let MilestoneReport::MilestoneSaveNotice {
            milestone_save_failure,
        } = milestone_report
        {
            session::milestone_writer_clear(
                milestone_session,
                milestone_tab,
                milestone_serial,
                milestone_save_failure.is_none(),
            );
            milestone_trace_write(
                milestone_session,
                course::milestone_save_format(milestone_save_failure),
            );
            return None;
        }
        let milestone_entry =
            session::milestone_entry_check(milestone_session, milestone_tab, milestone_serial)?;
        let milestone_arrival =
            session::milestone_arrival_apply(milestone_entry, milestone_report)?;
        milestone_trace_write(milestone_session, milestone_arrival.milestone_arrival_trace);
        milestone_trace_write(
            milestone_session,
            milestone_arrival.milestone_arrival_notice,
        );
        if let Some(milestone_order) = milestone_arrival.milestone_arrival_order {
            milestone_writer_run(milestone_session, milestone_tab, milestone_order);
        }
        milestone_next_run(milestone_session, milestone_tab);
        let milestone_entry = milestone_session.milestone_tabs.get_mut(&milestone_tab)?;
        Some(course::milestone_notice_create(milestone_entry))
    }
}

fn milestone_trace_write(
    milestone_session: &MilestoneSession,
    milestone_trace: Option<MilestoneTrace>,
) {
    if let Some(milestone_trace) = milestone_trace {
        milestone_session
            .milestone_supply
            .milestone_entrance
            .milestone_notice_record(
                conversion::milestone_severity_convert(milestone_trace.milestone_trace_severity),
                &milestone_trace.milestone_trace_summary,
                milestone_trace.milestone_trace_detail.as_deref(),
            );
    }
}

fn milestone_tokens_clear(milestone_session: &MilestoneSession, milestone_tokens: &[MarshalToken]) {
    let milestone_unit = &milestone_session.milestone_supply.milestone_entrance;
    for &milestone_token in milestone_tokens {
        let _ = milestone_unit.milestone_work_cancel(milestone_token);
        let _ = milestone_unit.milestone_work_clear(milestone_token);
    }
}

fn milestone_order_run(
    milestone_session: &MilestoneSession,
    milestone_tab: [u8; 16],
    milestone_serial: u64,
    milestone_order: MilestoneOrder,
    milestone_summary: Option<&str>,
) -> Option<MarshalToken> {
    let milestone_supply = milestone_session.milestone_supply.as_ref();
    let milestone_span_index = conversion::milestone_span_read(&milestone_order);
    let milestone_probe = milestone_span_index.and_then(|_| {
        let milestone_folder =
            PreferenceSource::preference_store_read(&milestone_supply.preference_entrance)
                .map(|(milestone_version, _)| {
                    milestone_version
                        .preference_snapshot
                        .preference_media_folder
                })
                .unwrap_or_default();
        milestone_supply
            .wayfinder_entrance
            .wayfinder_binary_resolve(&milestone_folder, WayfinderBinary::WayfinderBinaryProbe)
    });
    let milestone_task_wake = conversion::milestone_wake_build(
        &milestone_session.milestone_wake,
        milestone_tab,
        milestone_serial,
        milestone_span_index,
    );
    match conversion::milestone_order_convert(milestone_order, milestone_probe).and_then(
        |milestone_unit_order| {
            milestone_supply
                .milestone_entrance
                .milestone_work_start(milestone_unit_order, milestone_task_wake)
        },
    ) {
        Ok(milestone_token) => Some(milestone_token),
        Err(milestone_detail) => {
            milestone_trace_write(
                milestone_session,
                course::milestone_caution_format(milestone_summary, milestone_detail),
            );
            None
        }
    }
}

fn milestone_writer_run(
    milestone_session: &mut MilestoneSession,
    milestone_tab: [u8; 16],
    milestone_order: MilestoneOrder,
) {
    let milestone_counts = session::milestone_save_read(&milestone_order);
    let Some(milestone_entry) = milestone_session.milestone_tabs.get_mut(&milestone_tab) else {
        return;
    };
    let milestone_serial = milestone_entry.milestone_tab_serial;
    let milestone_token = milestone_entry.milestone_tab_writer.take();
    if let Some(milestone_token) = milestone_token {
        milestone_tokens_clear(milestone_session, &[milestone_token]);
    }
    let milestone_work = milestone_order_run(
        milestone_session,
        milestone_tab,
        milestone_serial,
        milestone_order,
        None,
    );
    if let Some(milestone_entry) = milestone_session.milestone_tabs.get_mut(&milestone_tab) {
        session::milestone_writer_set(milestone_entry, milestone_work, milestone_counts);
    }
}

fn milestone_next_run(milestone_session: &mut MilestoneSession, milestone_tab: [u8; 16]) {
    let Some(milestone_entry) = milestone_session.milestone_tabs.get_mut(&milestone_tab) else {
        return;
    };
    let milestone_serial = milestone_entry.milestone_tab_serial;
    match course::milestone_next_select(milestone_entry) {
        MilestoneFollowPlan::MilestoneFollowAbsence => {}
        MilestoneFollowPlan::MilestoneFollowStorage(milestone_order) => {
            milestone_writer_run(milestone_session, milestone_tab, milestone_order);
        }
        MilestoneFollowPlan::MilestoneFollowSpan(milestone_order) => {
            let milestone_work = milestone_order_run(
                milestone_session,
                milestone_tab,
                milestone_serial,
                milestone_order,
                Some("Keyframe span dispatch failed."),
            );
            if let Some(milestone_entry) = milestone_session.milestone_tabs.get_mut(&milestone_tab)
            {
                milestone_entry.milestone_tab_work = milestone_work;
            }
        }
    }
}

impl MilestoneContract for MilestoneEntrance {
    fn milestone_source_build(
        &self,
        milestone_path: String,
        footage_observation: &FootageObservation,
    ) -> MilestoneSource {
        session::milestone_source_build(milestone_path, footage_observation)
    }
    fn milestone_auto_read(&self, preference_session: &PreferenceSession) -> bool {
        session::milestone_level_check(&PreferenceContract::preference_frame_read(
            &PreferenceEntrance,
            preference_session,
        ))
    }
    fn milestone_start(
        &self,
        milestone_session: &mut MilestoneSession,
        milestone_tab: [u8; 16],
        milestone_source: MilestoneSource,
        milestone_cursor: u128,
        _milestone_cause: MilestoneCause,
    ) -> Option<MilestoneNotice> {
        let milestone_entry = session::milestone_tab_seek(milestone_session, milestone_tab);
        if course::milestone_reuse_check(milestone_entry, &milestone_source, milestone_cursor) {
            milestone_next_run(milestone_session, milestone_tab);
        } else {
            let milestone_tokens = session::milestone_tab_stop(milestone_entry);
            let milestone_order =
                course::milestone_tab_prepare(milestone_entry, milestone_source, milestone_cursor);
            let milestone_serial = milestone_entry.milestone_tab_serial;
            milestone_tokens_clear(milestone_session, &milestone_tokens);
            if let Some(milestone_order) = milestone_order {
                let milestone_work = milestone_order_run(
                    milestone_session,
                    milestone_tab,
                    milestone_serial,
                    milestone_order,
                    Some("Keyframe seal dispatch failed."),
                );
                if let Some(milestone_entry) =
                    milestone_session.milestone_tabs.get_mut(&milestone_tab)
                {
                    milestone_entry.milestone_tab_readiness = milestone_work.is_none();
                    milestone_entry.milestone_tab_work = milestone_work;
                }
            }
        }
        let milestone_entry = milestone_session.milestone_tabs.get_mut(&milestone_tab)?;
        Some(course::milestone_notice_create(milestone_entry))
    }
    fn milestone_resolve(
        &self,
        milestone_session: &mut MilestoneSession,
        milestone_tab: [u8; 16],
        milestone_cursor: u128,
        milestone_direction: MilestoneDirection,
    ) -> MilestoneLanding {
        let Some(milestone_entry) = milestone_session.milestone_tabs.get_mut(&milestone_tab) else {
            return MilestoneLanding::MilestoneLandingAbsence;
        };
        milestone_entry.milestone_tab_cursor = milestone_cursor;
        let (milestone_landing, milestone_trace) =
            session::milestone_move_apply(milestone_entry, milestone_direction);
        if milestone_landing == MilestoneLanding::MilestoneLandingSuspension {
            session::milestone_attempts_clear(milestone_entry);
        }
        milestone_trace_write(milestone_session, milestone_trace);
        if milestone_landing == MilestoneLanding::MilestoneLandingSuspension {
            milestone_next_run(milestone_session, milestone_tab);
        }
        milestone_landing
    }
    fn milestone_bounds_read(
        &self,
        milestone_session: &MilestoneSession,
        milestone_tab: [u8; 16],
        milestone_bounds: (u128, u128),
        milestone_entirety: bool,
    ) -> Option<MilestoneReading> {
        session::milestone_bounds_read(
            milestone_session,
            milestone_tab,
            milestone_bounds,
            milestone_entirety,
        )
    }
    fn milestone_tab_reset(
        &self,
        milestone_session: &mut MilestoneSession,
        milestone_tab: [u8; 16],
    ) -> Option<MilestoneNotice> {
        let (milestone_tokens, milestone_notice) =
            session::milestone_tab_reset(milestone_session, milestone_tab)?;
        milestone_tokens_clear(milestone_session, &milestone_tokens);
        Some(milestone_notice)
    }
    fn milestone_tab_remove(
        &self,
        milestone_session: &mut MilestoneSession,
        milestone_tab: [u8; 16],
    ) {
        let milestone_tokens = session::milestone_tab_delete(milestone_session, milestone_tab);
        milestone_tokens_clear(milestone_session, &milestone_tokens);
    }
    fn milestone_close(&self, milestone_session: &mut MilestoneSession) -> MilestoneDrain {
        MilestoneDrain {
            milestone_drain_supply: Arc::clone(&milestone_session.milestone_supply),
            milestone_drain_tokens: session::milestone_drain_read(milestone_session),
        }
    }
    fn milestone_drain_run(&self, milestone_drain: MilestoneDrain) {
        if !milestone_drain.milestone_drain_tokens.is_empty() {
            let _ = milestone_drain
                .milestone_drain_supply
                .milestone_entrance
                .milestone_drain_run(
                    &milestone_drain.milestone_drain_tokens,
                    MILESTONE_DRAIN_TIMEOUT,
                );
        }
    }
}
