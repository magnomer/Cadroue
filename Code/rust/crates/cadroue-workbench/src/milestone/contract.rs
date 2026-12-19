use alloc::{string::String, sync::Arc, vec::Vec};

use crate::footage::contract::FootageObservation;
use crate::preference::contract::PreferenceSession;

pub use crate::milestone::{MilestoneDrain, MilestoneSession};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MilestoneDirection {
    MilestonePreviousDirection,
    MilestoneNearestDirection,
    MilestoneNextDirection,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MilestoneCause {
    MilestoneAttachCause,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MilestoneLanding {
    MilestoneLandingMoment(u128),
    MilestoneLandingSuspension,
    MilestoneLandingAbsence,
    MilestoneLandingFailure,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MilestoneRange {
    pub milestone_range_origin: u128,
    pub milestone_range_limit: u128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MilestoneSeal {
    pub milestone_seal_path: String,
    pub milestone_seal_size: u64,
    pub milestone_seal_stamp: i64,
    pub milestone_seal_duration: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MilestoneBundle {
    pub milestone_bundle_anchors: Vec<u64>,
    pub milestone_bundle_spans: Vec<u32>,
    pub milestone_bundle_grid: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MilestoneSource {
    pub milestone_source_path: String,
    pub milestone_source_duration: u128,
    pub milestone_source_origin: Option<i64>,
    pub milestone_source_coding: Option<String>,
    pub milestone_source_rate: Option<(u32, u32)>,
    pub milestone_source_video: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MilestoneSpanReply {
    pub milestone_reply_anchors: Vec<u64>,
    pub milestone_reply_packets: u64,
    pub milestone_reply_keyframes: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MilestoneRefusal {
    MilestoneRefusalCancellation,
    MilestoneRefusalTimeout(String),
    MilestoneRefusalFailure(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MilestoneReport {
    MilestoneSealNotice {
        milestone_notice_seal: Result<MilestoneSeal, String>,
        milestone_notice_bundle: Result<Option<MilestoneBundle>, String>,
    },
    MilestoneSpanNotice {
        milestone_notice_index: u32,
        milestone_notice_reply: Result<MilestoneSpanReply, MilestoneRefusal>,
    },
    MilestoneSaveNotice {
        milestone_save_failure: Option<String>,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MilestoneNotice;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MilestoneReading {
    pub milestone_reading_anchors: Vec<u128>,
    pub milestone_reading_coverage: Vec<MilestoneRange>,
    pub milestone_reading_duration: u128,
}

pub type MilestoneWake = Arc<dyn Fn([u8; 16], u64, MilestoneReport) + Send + Sync>;

pub trait MilestoneContract {
    fn milestone_source_build(
        &self,
        milestone_path: String,
        footage_observation: &FootageObservation,
    ) -> MilestoneSource;

    fn milestone_auto_read(&self, preference_session: &PreferenceSession) -> bool;

    fn milestone_start(
        &self,
        milestone_session: &mut MilestoneSession,
        milestone_tab: [u8; 16],
        milestone_source: MilestoneSource,
        milestone_cursor: u128,
        milestone_cause: MilestoneCause,
    ) -> Option<MilestoneNotice>;

    fn milestone_resolve(
        &self,
        milestone_session: &mut MilestoneSession,
        milestone_tab: [u8; 16],
        milestone_cursor: u128,
        milestone_direction: MilestoneDirection,
    ) -> MilestoneLanding;

    fn milestone_bounds_read(
        &self,
        milestone_session: &MilestoneSession,
        milestone_tab: [u8; 16],
        milestone_bounds: (u128, u128),
        milestone_entirety: bool,
    ) -> Option<MilestoneReading>;

    fn milestone_tab_reset(
        &self,
        milestone_session: &mut MilestoneSession,
        milestone_tab: [u8; 16],
    ) -> Option<MilestoneNotice>;

    fn milestone_tab_remove(
        &self,
        milestone_session: &mut MilestoneSession,
        milestone_tab: [u8; 16],
    );

    fn milestone_close(&self, milestone_session: &mut MilestoneSession) -> MilestoneDrain;

    fn milestone_drain_run(&self, milestone_drain: MilestoneDrain);
}
