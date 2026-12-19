use alloc::vec::Vec;

use super::contract::{
    MilestoneDirection, MilestoneLanding, MilestoneRange, MilestoneReading, MilestoneSpanReply,
};
use super::session::MilestoneState;

pub(super) const MILESTONE_SPAN_GRID: u64 = 10_000;
const MILESTONE_NANOSECOND_FACTOR: u128 = 1_000_000;
const MILESTONE_RETRY_MAXIMUM: u8 = 3;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct MilestoneSpan {
    pub(super) milestone_span_index: u32,
    pub(super) milestone_span_origin: u64,
    pub(super) milestone_span_limit: u64,
}

pub(super) fn milestone_prediction_check(
    milestone_video: bool,
    milestone_coding: Option<&str>,
) -> bool {
    if !milestone_video {
        return false;
    }
    let Some(milestone_coding) = milestone_coding else {
        return true;
    };
    !matches!(
        milestone_coding.to_ascii_lowercase().as_str(),
        "prores" | "dnxhd" | "dnxhr" | "mjpeg" | "utvideo" | "ffv1" | "huffyuv" | "rawvideo"
    )
}

pub(super) fn milestone_duration_read(milestone_duration: u128) -> u64 {
    if milestone_duration == 0 {
        return 0;
    }
    let milestone_milliseconds = milestone_duration
        .saturating_add(MILESTONE_NANOSECOND_FACTOR - 1)
        .checked_div(MILESTONE_NANOSECOND_FACTOR)
        .unwrap_or(0);
    u64::try_from(milestone_milliseconds).unwrap_or(u64::MAX)
}

pub(super) fn milestone_batch_apply(
    milestone_state: &mut MilestoneState,
    milestone_index: u32,
    milestone_reply: MilestoneSpanReply,
) -> bool {
    for milestone_milliseconds in milestone_reply.milestone_reply_anchors {
        milestone_state
            .milestone_state_anchors
            .insert(milestone_milliseconds);
    }
    milestone_state
        .milestone_state_coverage
        .insert(milestone_index);
    milestone_state
        .milestone_state_attempts
        .remove(&milestone_index);
    milestone_state.milestone_state_packets = milestone_state
        .milestone_state_packets
        .saturating_add(milestone_reply.milestone_reply_packets);
    milestone_state.milestone_state_keyframes = milestone_state
        .milestone_state_keyframes
        .saturating_add(milestone_reply.milestone_reply_keyframes);
    if milestone_state.milestone_state_prediction
        && milestone_state.milestone_state_packets >= 24
        && milestone_state.milestone_state_packets == milestone_state.milestone_state_keyframes
    {
        milestone_state.milestone_state_prediction = false;
        return true;
    }
    false
}

pub(super) fn milestone_save_check(
    milestone_state: &MilestoneState,
    milestone_snapshot: Option<(usize, usize)>,
    milestone_force: bool,
) -> bool {
    let (milestone_anchor_base, milestone_coverage_base) = milestone_snapshot.unwrap_or((
        milestone_state.milestone_anchor_snapshot,
        milestone_state.milestone_coverage_snapshot,
    ));
    let milestone_variation = milestone_state.milestone_state_anchors.len()
        != milestone_anchor_base
        || milestone_state.milestone_state_coverage.len() != milestone_coverage_base;
    if !milestone_variation {
        return false;
    }
    if !milestone_force
        && milestone_state
            .milestone_state_coverage
            .len()
            .saturating_sub(milestone_coverage_base)
            < 4
    {
        return false;
    }
    true
}

pub(super) fn milestone_failure_record(
    milestone_state: &mut MilestoneState,
    milestone_index: u32,
) -> bool {
    let milestone_count = milestone_state
        .milestone_state_attempts
        .entry(milestone_index)
        .or_insert(0);
    *milestone_count = milestone_count.saturating_add(1);
    if *milestone_count >= MILESTONE_RETRY_MAXIMUM {
        milestone_state
            .milestone_state_abandonments
            .insert(milestone_index);
        return true;
    }
    false
}

pub(super) fn milestone_span_select(
    milestone_state: &MilestoneState,
    milestone_cursor: u128,
) -> Option<MilestoneSpan> {
    let milestone_duration = milestone_duration_read(milestone_state.milestone_state_duration);
    if milestone_duration == 0 {
        return None;
    }
    let milestone_total =
        u32::try_from(milestone_duration.div_ceil(MILESTONE_SPAN_GRID)).unwrap_or(u32::MAX);
    let milestone_cursor_millisecond = milestone_duration_read(milestone_cursor);
    let milestone_center = u32::try_from(
        milestone_cursor_millisecond
            .checked_div(MILESTONE_SPAN_GRID)
            .unwrap_or(0),
    )
    .unwrap_or(milestone_total);
    let mut milestone_candidate: Option<(u32, u32)> = None;
    for milestone_index in 0..milestone_total {
        if milestone_state
            .milestone_state_coverage
            .contains(&milestone_index)
            || milestone_state
                .milestone_state_abandonments
                .contains(&milestone_index)
        {
            continue;
        }
        let milestone_distance = milestone_index.abs_diff(milestone_center);
        if milestone_candidate.is_none_or(|(_, milestone_previous_distance)| {
            milestone_distance < milestone_previous_distance
        }) {
            milestone_candidate = Some((milestone_index, milestone_distance));
        }
    }
    let (milestone_index, _) = milestone_candidate?;
    let milestone_origin = u64::from(milestone_index).saturating_mul(MILESTONE_SPAN_GRID);
    let milestone_limit = milestone_origin
        .saturating_add(MILESTONE_SPAN_GRID)
        .min(milestone_duration);
    Some(MilestoneSpan {
        milestone_span_index: milestone_index,
        milestone_span_origin: milestone_origin,
        milestone_span_limit: milestone_limit,
    })
}

pub(super) fn milestone_move_resolve(
    milestone_state: &MilestoneState,
    milestone_cursor: u128,
    milestone_direction: MilestoneDirection,
) -> MilestoneLanding {
    if !milestone_state.milestone_state_prediction {
        return MilestoneLanding::MilestoneLandingMoment(milestone_cursor);
    }
    let milestone_cursor_millisecond = milestone_duration_read(milestone_cursor);
    let milestone_span = u32::try_from(
        milestone_cursor_millisecond
            .checked_div(MILESTONE_SPAN_GRID)
            .unwrap_or(0),
    )
    .unwrap_or(0);
    if milestone_state
        .milestone_state_abandonments
        .contains(&milestone_span)
    {
        return MilestoneLanding::MilestoneLandingFailure;
    }
    let milestone_candidate = match milestone_direction {
        MilestoneDirection::MilestonePreviousDirection => milestone_state
            .milestone_state_anchors
            .range(..milestone_cursor_millisecond)
            .next_back()
            .copied(),
        MilestoneDirection::MilestoneNextDirection => milestone_state
            .milestone_state_anchors
            .range(milestone_cursor_millisecond.saturating_add(1)..)
            .next()
            .copied(),
        MilestoneDirection::MilestoneNearestDirection => {
            let milestone_previous_anchor = milestone_state
                .milestone_state_anchors
                .range(..=milestone_cursor_millisecond)
                .next_back()
                .copied();
            let milestone_following_anchor = milestone_state
                .milestone_state_anchors
                .range(milestone_cursor_millisecond..)
                .next()
                .copied();
            match (milestone_previous_anchor, milestone_following_anchor) {
                (Some(milestone_earlier_anchor), Some(milestone_later_anchor)) => {
                    if milestone_cursor_millisecond.saturating_sub(milestone_earlier_anchor)
                        <= milestone_later_anchor.saturating_sub(milestone_cursor_millisecond)
                    {
                        Some(milestone_earlier_anchor)
                    } else {
                        Some(milestone_later_anchor)
                    }
                }
                (milestone_earlier_anchor, milestone_later_anchor) => {
                    milestone_earlier_anchor.or(milestone_later_anchor)
                }
            }
        }
    };
    if let Some(milestone_found) = milestone_candidate {
        return MilestoneLanding::MilestoneLandingMoment(
            u128::from(milestone_found).saturating_mul(MILESTONE_NANOSECOND_FACTOR),
        );
    }
    if milestone_state
        .milestone_state_coverage
        .contains(&milestone_span)
    {
        MilestoneLanding::MilestoneLandingAbsence
    } else {
        MilestoneLanding::MilestoneLandingSuspension
    }
}

fn milestone_coverage_read(milestone_state: &MilestoneState) -> Vec<MilestoneRange> {
    let milestone_duration = milestone_state.milestone_state_duration;
    let mut milestone_ranges: Vec<MilestoneRange> = Vec::new();
    for &milestone_index in &milestone_state.milestone_state_coverage {
        let milestone_origin = u128::from(milestone_index)
            .saturating_mul(u128::from(MILESTONE_SPAN_GRID))
            .saturating_mul(MILESTONE_NANOSECOND_FACTOR)
            .min(milestone_duration);
        let milestone_limit = u128::from(milestone_index.saturating_add(1))
            .saturating_mul(u128::from(MILESTONE_SPAN_GRID))
            .saturating_mul(MILESTONE_NANOSECOND_FACTOR)
            .min(milestone_duration);
        if let Some(milestone_tail_range) = milestone_ranges.last_mut()
            && milestone_origin <= milestone_tail_range.milestone_range_limit
        {
            milestone_tail_range.milestone_range_limit = milestone_tail_range
                .milestone_range_limit
                .max(milestone_limit);
        } else {
            milestone_ranges.push(MilestoneRange {
                milestone_range_origin: milestone_origin,
                milestone_range_limit: milestone_limit,
            });
        }
    }
    milestone_ranges
}

pub(super) fn milestone_bounds_read(
    milestone_state: &MilestoneState,
    milestone_bounds: (u128, u128),
    milestone_entirety: bool,
) -> MilestoneReading {
    let milestone_duration = milestone_state.milestone_state_duration;
    if milestone_duration == 0 {
        return MilestoneReading {
            milestone_reading_anchors: Vec::new(),
            milestone_reading_coverage: Vec::new(),
            milestone_reading_duration: 0,
        };
    }
    let milestone_ranges = milestone_coverage_read(milestone_state);
    if milestone_entirety {
        return MilestoneReading {
            milestone_reading_anchors: Vec::new(),
            milestone_reading_coverage: milestone_ranges,
            milestone_reading_duration: milestone_duration,
        };
    }
    let milestone_origin = milestone_bounds.0.min(milestone_duration);
    let milestone_limit = milestone_bounds
        .1
        .min(milestone_duration)
        .max(milestone_origin);
    let milestone_anchors = milestone_state
        .milestone_state_anchors
        .iter()
        .map(|milestone_millisecond| {
            u128::from(*milestone_millisecond).saturating_mul(MILESTONE_NANOSECOND_FACTOR)
        })
        .filter(|milestone_nanosecond| {
            *milestone_nanosecond >= milestone_origin && *milestone_nanosecond <= milestone_limit
        })
        .collect();
    let milestone_coverage = milestone_ranges
        .into_iter()
        .filter_map(|milestone_range| {
            let milestone_range_origin =
                milestone_range.milestone_range_origin.max(milestone_origin);
            let milestone_range_limit = milestone_range.milestone_range_limit.min(milestone_limit);
            (milestone_range_limit > milestone_range_origin).then_some(MilestoneRange {
                milestone_range_origin,
                milestone_range_limit,
            })
        })
        .collect();
    MilestoneReading {
        milestone_reading_anchors: milestone_anchors,
        milestone_reading_coverage: milestone_coverage,
        milestone_reading_duration: milestone_duration,
    }
}
