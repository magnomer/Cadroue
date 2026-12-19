use alloc::string::String;

use super::contract::{
    MilestoneBundle, MilestoneDirection, MilestoneLanding, MilestoneNotice, MilestoneRefusal,
    MilestoneSeal, MilestoneSource, MilestoneSpanReply,
};
use super::index::{self, MILESTONE_SPAN_GRID, MilestoneSpan};
use super::session::MilestoneTab;

const MILESTONE_DETAIL_LIMIT: usize = 2000;
const MILESTONE_TRACE_NOTICE: u8 = 0;
const MILESTONE_TRACE_CAUTION: u8 = 1;
const MILESTONE_TRACE_FAILURE: u8 = 2;

pub(super) struct MilestoneSpanOrder {
    pub(super) milestone_order_path: String,
    pub(super) milestone_order_origin: Option<i64>,
    pub(super) milestone_order_span: MilestoneSpan,
}

pub(super) enum MilestoneOrder {
    MilestoneSealOrder {
        milestone_order_path: String,
        milestone_order_duration: u64,
    },
    MilestoneSpanOrder(MilestoneSpanOrder),
    MilestoneSaveOrder {
        milestone_order_seal: MilestoneSeal,
        milestone_order_bundle: MilestoneBundle,
    },
}

pub(super) struct MilestoneTrace {
    pub(super) milestone_trace_severity: u8,
    pub(super) milestone_trace_summary: String,
    pub(super) milestone_trace_detail: Option<String>,
}

pub(super) enum MilestoneSpanPlan {
    MilestoneSpanAbsence,
    MilestoneSpanStorage(MilestoneOrder),
    MilestoneSpanTrace(MilestoneTrace),
    MilestoneSpanCompletion,
}

pub(super) enum MilestoneFollowPlan {
    MilestoneFollowAbsence,
    MilestoneFollowStorage(MilestoneOrder),
    MilestoneFollowSpan(MilestoneOrder),
}

pub(super) fn milestone_reuse_check(
    milestone_entry: &mut MilestoneTab,
    milestone_source: &MilestoneSource,
    milestone_cursor: u128,
) -> bool {
    let milestone_equality = milestone_entry.milestone_tab_state.is_some()
        && (milestone_entry.milestone_tab_readiness
            || milestone_entry.milestone_tab_work.is_some())
        && milestone_entry
            .milestone_tab_source
            .as_ref()
            .is_some_and(|milestone_current| {
                milestone_source_check(milestone_current, milestone_source)
            });
    if milestone_equality {
        if milestone_entry.milestone_tab_cursor != milestone_cursor {
            milestone_entry.milestone_tab_direction = None;
        }
        milestone_entry.milestone_tab_cursor = milestone_cursor;
        super::session::milestone_attempts_clear(milestone_entry);
    }
    milestone_equality
}

fn milestone_source_check(
    milestone_current: &MilestoneSource,
    milestone_candidate: &MilestoneSource,
) -> bool {
    milestone_current
        .milestone_source_path
        .eq_ignore_ascii_case(&milestone_candidate.milestone_source_path)
        && milestone_current.milestone_source_duration
            == milestone_candidate.milestone_source_duration
        && milestone_current.milestone_source_origin == milestone_candidate.milestone_source_origin
        && milestone_current.milestone_source_coding == milestone_candidate.milestone_source_coding
        && milestone_current.milestone_source_rate == milestone_candidate.milestone_source_rate
        && milestone_current.milestone_source_video == milestone_candidate.milestone_source_video
}

fn milestone_detail_format(milestone_detail: String) -> String {
    if milestone_detail.chars().count() <= MILESTONE_DETAIL_LIMIT {
        return milestone_detail;
    }
    milestone_detail
        .chars()
        .take(MILESTONE_DETAIL_LIMIT)
        .collect()
}

fn milestone_trace_build(
    milestone_trace_severity: u8,
    milestone_trace_summary: &str,
    milestone_trace_detail: Option<String>,
) -> MilestoneTrace {
    MilestoneTrace {
        milestone_trace_severity,
        milestone_trace_summary: String::from(milestone_trace_summary),
        milestone_trace_detail: milestone_trace_detail.map(milestone_detail_format),
    }
}

fn milestone_save_build(
    milestone_entry: &MilestoneTab,
    milestone_force: bool,
) -> Option<MilestoneOrder> {
    let milestone_seal = milestone_entry.milestone_tab_seal.as_ref()?;
    let milestone_state = milestone_entry.milestone_tab_state.as_ref()?;
    if !milestone_state.milestone_state_prediction
        || !index::milestone_save_check(
            milestone_state,
            milestone_entry.milestone_writer_snapshot,
            milestone_force,
        )
    {
        return None;
    }
    Some(MilestoneOrder::MilestoneSaveOrder {
        milestone_order_seal: milestone_seal.clone(),
        milestone_order_bundle: MilestoneBundle {
            milestone_bundle_anchors: milestone_state
                .milestone_state_anchors
                .iter()
                .copied()
                .collect(),
            milestone_bundle_spans: milestone_state
                .milestone_state_coverage
                .iter()
                .copied()
                .collect(),
            milestone_bundle_grid: MILESTONE_SPAN_GRID,
        },
    })
}

fn milestone_span_build(
    milestone_entry: &MilestoneTab,
    milestone_span: MilestoneSpan,
) -> Option<MilestoneOrder> {
    let milestone_source = milestone_entry.milestone_tab_source.as_ref()?;
    Some(MilestoneOrder::MilestoneSpanOrder(MilestoneSpanOrder {
        milestone_order_path: milestone_source.milestone_source_path.clone(),
        milestone_order_origin: milestone_source.milestone_source_origin,
        milestone_order_span: milestone_span,
    }))
}

pub(super) fn milestone_notice_create(milestone_entry: &mut MilestoneTab) -> MilestoneNotice {
    milestone_entry.milestone_tab_stamp = milestone_entry.milestone_tab_stamp.saturating_add(1);
    MilestoneNotice
}

pub(super) fn milestone_seal_apply(
    milestone_entry: &mut MilestoneTab,
    milestone_seal: Result<MilestoneSeal, String>,
    milestone_bundle: Result<Option<MilestoneBundle>, String>,
) -> Option<MilestoneTrace> {
    milestone_entry.milestone_tab_readiness = true;
    match milestone_seal {
        Ok(milestone_seal) => {
            milestone_entry.milestone_tab_seal = Some(milestone_seal);
            match milestone_bundle {
                Ok(Some(milestone_bundle)) => {
                    if let Some(milestone_state) = milestone_entry.milestone_tab_state.as_mut() {
                        milestone_state
                            .milestone_state_anchors
                            .extend(milestone_bundle.milestone_bundle_anchors);
                        milestone_state
                            .milestone_state_coverage
                            .extend(milestone_bundle.milestone_bundle_spans);
                        milestone_state.milestone_anchor_snapshot =
                            milestone_state.milestone_state_anchors.len();
                        milestone_state.milestone_coverage_snapshot =
                            milestone_state.milestone_state_coverage.len();
                    }
                    None
                }
                Ok(None) => None,
                Err(milestone_detail) => {
                    milestone_caution_format(Some("Keyframe cache read failed."), milestone_detail)
                }
            }
        }
        Err(milestone_detail) => {
            milestone_caution_format(Some("Keyframe source seal read failed."), milestone_detail)
        }
    }
}

pub(super) fn milestone_span_apply(
    milestone_entry: &mut MilestoneTab,
    milestone_index: u32,
    milestone_reply: Result<MilestoneSpanReply, MilestoneRefusal>,
) -> MilestoneSpanPlan {
    match milestone_reply {
        Ok(milestone_reply) => {
            let Some(milestone_state) = milestone_entry.milestone_tab_state.as_mut() else {
                return MilestoneSpanPlan::MilestoneSpanCompletion;
            };
            if index::milestone_batch_apply(milestone_state, milestone_index, milestone_reply) {
                return MilestoneSpanPlan::MilestoneSpanTrace(milestone_trace_build(
                    MILESTONE_TRACE_NOTICE,
                    "Promoted source to intra-only keyframe navigation.",
                    None,
                ));
            }
            if let Some(milestone_order) = milestone_save_build(milestone_entry, false) {
                return MilestoneSpanPlan::MilestoneSpanStorage(milestone_order);
            }
            MilestoneSpanPlan::MilestoneSpanCompletion
        }
        Err(MilestoneRefusal::MilestoneRefusalCancellation) => {
            MilestoneSpanPlan::MilestoneSpanAbsence
        }
        Err(
            MilestoneRefusal::MilestoneRefusalTimeout(milestone_detail)
            | MilestoneRefusal::MilestoneRefusalFailure(milestone_detail),
        ) => {
            let milestone_abandonment =
                milestone_entry
                    .milestone_tab_state
                    .as_mut()
                    .is_some_and(|milestone_state| {
                        index::milestone_failure_record(milestone_state, milestone_index)
                    });
            MilestoneSpanPlan::MilestoneSpanTrace(milestone_failure_format(
                milestone_abandonment,
                milestone_detail,
            ))
        }
    }
}

pub(super) fn milestone_next_select(milestone_entry: &mut MilestoneTab) -> MilestoneFollowPlan {
    if milestone_entry.milestone_tab_work.is_some() || !milestone_entry.milestone_tab_readiness {
        return MilestoneFollowPlan::MilestoneFollowAbsence;
    }
    let milestone_cursor = milestone_entry.milestone_tab_cursor;
    let Some(milestone_state) = milestone_entry.milestone_tab_state.as_mut() else {
        return MilestoneFollowPlan::MilestoneFollowAbsence;
    };
    if !milestone_state.milestone_state_prediction {
        return MilestoneFollowPlan::MilestoneFollowAbsence;
    }
    let Some(milestone_span) = index::milestone_span_select(milestone_state, milestone_cursor)
    else {
        return milestone_save_build(milestone_entry, true).map_or(
            MilestoneFollowPlan::MilestoneFollowAbsence,
            MilestoneFollowPlan::MilestoneFollowStorage,
        );
    };
    milestone_span_build(milestone_entry, milestone_span).map_or(
        MilestoneFollowPlan::MilestoneFollowAbsence,
        MilestoneFollowPlan::MilestoneFollowSpan,
    )
}

pub(super) fn milestone_caution_format(
    milestone_summary: Option<&str>,
    milestone_detail: String,
) -> Option<MilestoneTrace> {
    milestone_summary.map(|milestone_summary| {
        milestone_trace_build(
            MILESTONE_TRACE_CAUTION,
            milestone_summary,
            Some(milestone_detail),
        )
    })
}

pub(super) fn milestone_save_format(milestone_detail: Option<String>) -> Option<MilestoneTrace> {
    milestone_detail.and_then(|milestone_detail| {
        milestone_caution_format(Some("Keyframe cache write failed."), milestone_detail)
    })
}

fn milestone_failure_format(
    milestone_abandonment: bool,
    milestone_detail: String,
) -> MilestoneTrace {
    let (milestone_severity, milestone_summary) = if milestone_abandonment {
        (
            MILESTONE_TRACE_FAILURE,
            "Keyframe scan abandoned span after repeated failures.",
        )
    } else {
        (
            MILESTONE_TRACE_CAUTION,
            "Keyframe scan span failed; will retry.",
        )
    };
    milestone_trace_build(
        milestone_severity,
        milestone_summary,
        Some(milestone_detail),
    )
}

pub(super) fn milestone_tab_prepare(
    milestone_entry: &mut MilestoneTab,
    milestone_source: MilestoneSource,
    milestone_cursor: u128,
) -> Option<MilestoneOrder> {
    let milestone_prediction = index::milestone_prediction_check(
        milestone_source.milestone_source_video,
        milestone_source.milestone_source_coding.as_deref(),
    );
    let milestone_state = super::session::milestone_state_create(
        milestone_source.milestone_source_duration,
        milestone_prediction,
    );
    let milestone_duration =
        index::milestone_duration_read(milestone_source.milestone_source_duration);
    let milestone_eligibility =
        milestone_state.milestone_state_prediction && milestone_duration > 0;
    let milestone_path = milestone_source.milestone_source_path.clone();
    super::session::milestone_tab_clear(milestone_entry);
    milestone_entry.milestone_tab_source = Some(milestone_source);
    milestone_entry.milestone_tab_state = Some(milestone_state);
    milestone_entry.milestone_tab_cursor = milestone_cursor;
    milestone_entry.milestone_tab_readiness = !milestone_eligibility;
    milestone_eligibility.then_some(MilestoneOrder::MilestoneSealOrder {
        milestone_order_path: milestone_path,
        milestone_order_duration: milestone_duration,
    })
}

pub(super) fn milestone_landing_apply(
    milestone_entry: &mut MilestoneTab,
    milestone_direction: MilestoneDirection,
    milestone_landing: MilestoneLanding,
) -> Option<MilestoneTrace> {
    match milestone_landing {
        MilestoneLanding::MilestoneLandingSuspension => {
            milestone_entry.milestone_tab_direction = Some(milestone_direction);
            None
        }
        MilestoneLanding::MilestoneLandingFailure => {
            milestone_entry.milestone_tab_direction = None;
            Some(milestone_trace_build(
                MILESTONE_TRACE_CAUTION,
                "Keyframe navigation could not resolve due to abandoned span.",
                None,
            ))
        }
        MilestoneLanding::MilestoneLandingMoment(_) | MilestoneLanding::MilestoneLandingAbsence => {
            milestone_entry.milestone_tab_direction = None;
            None
        }
    }
}
