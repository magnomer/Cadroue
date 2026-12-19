use alloc::{boxed::Box, string::String, vec::Vec};

use crate::marshal::contract::{MarshalStatus, MarshalToken, MarshalWake};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MilestoneSeverity {
    MilestoneSeverityInfo,
    MilestoneSeverityCaution,
    MilestoneSeverityFault,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MilestoneStamp {
    pub milestone_stamp_path: String,
    pub milestone_stamp_size: u64,
    pub milestone_stamp_time: i64,
    pub milestone_stamp_duration: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MilestoneBundle {
    pub milestone_bundle_anchors: Vec<u64>,
    pub milestone_bundle_spans: Vec<u32>,
    pub milestone_bundle_grid: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MilestoneSpanOrder {
    pub milestone_order_probe: String,
    pub milestone_order_path: String,
    pub milestone_order_origin: Option<i64>,
    pub milestone_order_index: u32,
    pub milestone_order_head: u64,
    pub milestone_order_tail: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MilestoneOrder {
    MilestoneProbeOrder {
        milestone_order_path: String,
        milestone_order_duration: u64,
    },
    MilestoneSpanOrder(MilestoneSpanOrder),
    MilestoneSaveOrder {
        milestone_order_stamp: MilestoneStamp,
        milestone_order_bundle: MilestoneBundle,
    },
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
    MilestoneRefusalUnavailability(String),
    MilestoneRefusalFailure(String),
    MilestoneRefusalCleanup {
        milestone_cleanup_initiator: Box<MilestoneRefusal>,
        milestone_cleanup_detail: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MilestoneReport {
    MilestoneProbeNotice {
        milestone_notice_stamp: Result<MilestoneStamp, String>,
        milestone_notice_bundle: Result<Option<MilestoneBundle>, String>,
    },
    MilestoneSpanNotice {
        milestone_notice_index: u32,
        milestone_notice_reply: Result<MilestoneSpanReply, MilestoneRefusal>,
    },
    MilestoneSaveNotice {
        milestone_notice_result: Result<bool, String>,
    },
}

pub trait MilestoneContract {
    fn milestone_work_start(
        &self,
        milestone_order: MilestoneOrder,
        milestone_wake: Option<MarshalWake<MilestoneReport>>,
    ) -> Result<MarshalToken, String>;

    fn milestone_work_cancel(&self, milestone_token: MarshalToken) -> MarshalStatus;

    fn milestone_work_clear(&self, milestone_token: MarshalToken) -> MarshalStatus;

    fn milestone_drain_run(
        &self,
        milestone_token_list: &[MarshalToken],
        milestone_timeout: u64,
    ) -> Vec<MarshalStatus>;

    fn milestone_notice_record(
        &self,
        milestone_severity: MilestoneSeverity,
        milestone_summary: &str,
        milestone_detail: Option<&str>,
    );
}
