use alloc::vec::Vec;

use crate::notary::contract::NOTARY_SECOND_SCALE;
use crate::surveyor::contract::{SurveyorRange, SurveyorSample};

use super::finding::surveyor_sample_prepare;

const SURVEYOR_FADE_DROP: f64 = 15.0;
const SURVEYOR_FADE_SLOPE: f64 = 2.0;
const SURVEYOR_FADE_GAP: f64 = 0.15;
const SURVEYOR_FADE_EDGE: f64 = 0.15;
const SURVEYOR_FADE_RADIUS: f64 = 0.067;
const SURVEYOR_SLOPE_SPAN: f64 = 0.133;
const SURVEYOR_HOLD_SPAN: f64 = 0.17;
const SURVEYOR_KNEE_MINIMUM: f64 = 1.5;
const SURVEYOR_KNEE_RATIO: f64 = 0.03;

pub(super) fn surveyor_fade_resolve(
    mut surveyor_samples: Vec<SurveyorSample>,
    surveyor_ceiling: f64,
    surveyor_minimum: f64,
    surveyor_interval: f64,
    surveyor_duration: u128,
    surveyor_edge: bool,
) -> Vec<SurveyorRange> {
    surveyor_samples.retain(|surveyor_sample| surveyor_sample.surveyor_sample_value.is_finite());
    if surveyor_samples.len() < 3 {
        return Vec::new();
    }

    let (surveyor_seconds, surveyor_prefix) = surveyor_sample_prepare(&mut surveyor_samples);
    let surveyor_curve = surveyor_fade_build(&surveyor_seconds, &surveyor_prefix);
    let surveyor_core_list =
        surveyor_core_find(&surveyor_samples, &surveyor_seconds, surveyor_ceiling);
    let surveyor_span = surveyor_duration as f64 * NOTARY_SECOND_SCALE;
    let mut surveyor_ranges = Vec::new();

    for (surveyor_core_origin, surveyor_core_end) in surveyor_core_list {
        let (Some(surveyor_slice), Some(&surveyor_head), Some(&surveyor_tail)) = (
            surveyor_samples.get(surveyor_core_origin..=surveyor_core_end),
            surveyor_seconds.get(surveyor_core_origin),
            surveyor_seconds.get(surveyor_core_end),
        ) else {
            continue;
        };
        let surveyor_base = surveyor_slice
            .iter()
            .map(|surveyor_sample| surveyor_sample.surveyor_sample_value)
            .fold(f64::INFINITY, f64::min);
        let surveyor_origin_flag = surveyor_head <= SURVEYOR_FADE_EDGE;
        let surveyor_end_flag =
            surveyor_duration > 0 && (surveyor_span - surveyor_tail) <= SURVEYOR_FADE_EDGE;

        let surveyor_origin_time = (!surveyor_origin_flag)
            .then(|| {
                surveyor_ramp_find(
                    &surveyor_samples,
                    &surveyor_seconds,
                    &surveyor_curve,
                    surveyor_core_origin,
                    surveyor_base,
                    surveyor_minimum,
                    surveyor_interval,
                    false,
                )
            })
            .flatten()
            .and_then(|surveyor_index| surveyor_samples.get(surveyor_index))
            .map(|surveyor_sample| surveyor_sample.surveyor_sample_time);
        let surveyor_end_time = (!surveyor_end_flag)
            .then(|| {
                surveyor_ramp_find(
                    &surveyor_samples,
                    &surveyor_seconds,
                    &surveyor_curve,
                    surveyor_core_end,
                    surveyor_base,
                    surveyor_minimum,
                    surveyor_interval,
                    true,
                )
            })
            .flatten()
            .and_then(|surveyor_index| surveyor_samples.get(surveyor_index))
            .map(|surveyor_sample| surveyor_sample.surveyor_sample_time);

        if let (Some(surveyor_range_origin), Some(surveyor_range_end)) =
            (surveyor_origin_time, surveyor_end_time)
        {
            surveyor_ranges.push(SurveyorRange {
                surveyor_range_origin,
                surveyor_range_end,
            });
        } else if surveyor_edge
            && surveyor_origin_flag
            && let Some(surveyor_range_end) = surveyor_end_time
        {
            surveyor_ranges.push(SurveyorRange {
                surveyor_range_origin: 0,
                surveyor_range_end,
            });
        } else if surveyor_edge
            && surveyor_end_flag
            && let Some(surveyor_range_origin) = surveyor_origin_time
            && surveyor_range_origin < surveyor_duration
        {
            surveyor_ranges.push(SurveyorRange {
                surveyor_range_origin,
                surveyor_range_end: surveyor_duration,
            });
        }
    }

    surveyor_ranges
}

fn surveyor_fade_build(surveyor_seconds: &[f64], surveyor_prefix: &[f64]) -> Vec<f64> {
    let surveyor_count = surveyor_seconds.len();
    let mut surveyor_curve = Vec::with_capacity(surveyor_count);
    let mut surveyor_head = 0;
    let mut surveyor_tail = 0;
    for (surveyor_index, &surveyor_moment) in surveyor_seconds.iter().enumerate() {
        while surveyor_head < surveyor_index
            && surveyor_seconds
                .get(surveyor_head)
                .is_some_and(|&surveyor_value| {
                    surveyor_value < surveyor_moment - SURVEYOR_FADE_RADIUS
                })
        {
            surveyor_head += 1;
        }
        while surveyor_tail < surveyor_count
            && surveyor_seconds
                .get(surveyor_tail)
                .is_some_and(|&surveyor_value| {
                    surveyor_value <= surveyor_moment + SURVEYOR_FADE_RADIUS
                })
        {
            surveyor_tail += 1;
        }
        let surveyor_span = surveyor_tail.saturating_sub(surveyor_head).max(1) as f64;
        let surveyor_value = match (
            surveyor_prefix.get(surveyor_tail),
            surveyor_prefix.get(surveyor_head),
        ) {
            (Some(&surveyor_end), Some(&surveyor_origin)) => {
                (surveyor_end - surveyor_origin) * surveyor_span.recip()
            }
            _ => 0.0,
        };
        surveyor_curve.push(surveyor_value);
    }

    surveyor_curve
}

fn surveyor_core_find(
    surveyor_samples: &[SurveyorSample],
    surveyor_seconds: &[f64],
    surveyor_ceiling: f64,
) -> Vec<(usize, usize)> {
    let mut surveyor_core_list: Vec<(usize, usize)> = Vec::new();
    let mut surveyor_index = 0;
    while let Some(surveyor_sample) = surveyor_samples.get(surveyor_index) {
        if surveyor_sample.surveyor_sample_value <= surveyor_ceiling {
            let surveyor_core_origin = surveyor_index;
            while surveyor_samples
                .get(surveyor_index)
                .is_some_and(|surveyor_item| {
                    surveyor_item.surveyor_sample_value <= surveyor_ceiling
                })
            {
                surveyor_index += 1;
            }
            let surveyor_core_end = surveyor_index.saturating_sub(1);
            if let Some(surveyor_core) = surveyor_core_list.last_mut()
                && let (Some(&surveyor_origin_moment), Some(&surveyor_previous_moment)) = (
                    surveyor_seconds.get(surveyor_core_origin),
                    surveyor_seconds.get(surveyor_core.1),
                )
                && surveyor_origin_moment - surveyor_previous_moment < SURVEYOR_FADE_GAP
            {
                surveyor_core.1 = surveyor_core_end;
            } else {
                surveyor_core_list.push((surveyor_core_origin, surveyor_core_end));
            }
        } else {
            surveyor_index += 1;
        }
    }

    surveyor_core_list
}

#[allow(clippy::too_many_arguments)]
fn surveyor_ramp_find(
    surveyor_samples: &[SurveyorSample],
    surveyor_seconds: &[f64],
    surveyor_curve: &[f64],
    surveyor_core: usize,
    surveyor_base: f64,
    surveyor_minimum: f64,
    surveyor_interval: f64,
    surveyor_ascent: bool,
) -> Option<usize> {
    let surveyor_moment = *surveyor_seconds.get(surveyor_core)?;
    let mut surveyor_peak_index = surveyor_core;
    let mut surveyor_peak_value = *surveyor_curve.get(surveyor_core)?;
    let mut surveyor_hold: Option<f64> = None;
    let mut surveyor_cursor = if surveyor_ascent {
        surveyor_core.checked_add(1)?
    } else {
        surveyor_core.checked_sub(1)?
    };

    while let (Some(&surveyor_cursor_moment), Some(&surveyor_cursor_value)) = (
        surveyor_seconds.get(surveyor_cursor),
        surveyor_curve.get(surveyor_cursor),
    ) {
        if (surveyor_cursor_moment - surveyor_moment).abs() > surveyor_interval {
            break;
        }

        let surveyor_slope = surveyor_slope_read(surveyor_seconds, surveyor_curve, surveyor_cursor);
        if surveyor_cursor_value > surveyor_peak_value {
            surveyor_peak_value = surveyor_cursor_value;
            surveyor_peak_index = surveyor_cursor;
        }

        let surveyor_descent = if surveyor_ascent {
            surveyor_slope > SURVEYOR_FADE_SLOPE
        } else {
            surveyor_slope < -SURVEYOR_FADE_SLOPE
        };
        if surveyor_descent {
            surveyor_hold = None;
        } else if let Some(surveyor_origin) = surveyor_hold {
            if (surveyor_cursor_moment - surveyor_origin).abs() >= SURVEYOR_HOLD_SPAN {
                break;
            }
        } else {
            surveyor_hold = Some(surveyor_cursor_moment);
        }

        if surveyor_ascent {
            surveyor_cursor += 1;
        } else if surveyor_cursor == 0 {
            break;
        } else {
            surveyor_cursor -= 1;
        }
    }

    if surveyor_peak_value - surveyor_base < SURVEYOR_FADE_DROP {
        return None;
    }

    let surveyor_knee_index = surveyor_knee_find(
        surveyor_samples,
        surveyor_seconds,
        surveyor_core,
        surveyor_peak_index,
        surveyor_base,
        surveyor_ascent,
    );
    let surveyor_knee_moment = *surveyor_seconds.get(surveyor_knee_index)?;
    ((surveyor_knee_moment - surveyor_moment).abs() >= surveyor_minimum)
        .then_some(surveyor_knee_index)
}

fn surveyor_knee_find(
    surveyor_samples: &[SurveyorSample],
    surveyor_seconds: &[f64],
    surveyor_core: usize,
    surveyor_peak_index: usize,
    surveyor_base: f64,
    surveyor_ascent: bool,
) -> usize {
    let Some(&surveyor_moment) = surveyor_seconds.get(surveyor_peak_index) else {
        return surveyor_peak_index;
    };
    let (surveyor_head, surveyor_tail) = if surveyor_ascent {
        let surveyor_limit = surveyor_seconds.partition_point(|surveyor_value| {
            *surveyor_value <= surveyor_moment + SURVEYOR_SLOPE_SPAN
        });
        (
            surveyor_peak_index,
            surveyor_limit.max(surveyor_peak_index + 1),
        )
    } else {
        let surveyor_origin = surveyor_seconds.partition_point(|surveyor_value| {
            *surveyor_value < surveyor_moment - SURVEYOR_SLOPE_SPAN
        });
        (
            surveyor_origin.min(surveyor_peak_index),
            surveyor_peak_index + 1,
        )
    };
    let Some(surveyor_slice) = surveyor_samples.get(surveyor_head..surveyor_tail) else {
        return surveyor_peak_index;
    };
    let surveyor_plateau = surveyor_median_read(surveyor_slice);
    let surveyor_threshold = surveyor_plateau
        - SURVEYOR_KNEE_MINIMUM.max(SURVEYOR_KNEE_RATIO * (surveyor_plateau - surveyor_base));

    let mut surveyor_knee_index = surveyor_peak_index;
    let mut surveyor_index = surveyor_peak_index;
    while surveyor_samples
        .get(surveyor_index)
        .is_some_and(|surveyor_sample| surveyor_sample.surveyor_sample_value >= surveyor_threshold)
    {
        surveyor_knee_index = surveyor_index;
        if surveyor_index == surveyor_core {
            break;
        }
        surveyor_index = if surveyor_ascent {
            surveyor_index.saturating_sub(1)
        } else {
            surveyor_index + 1
        };
    }

    surveyor_knee_index
}

fn surveyor_slope_read(
    surveyor_seconds: &[f64],
    surveyor_curve: &[f64],
    surveyor_index: usize,
) -> f64 {
    let Some(&surveyor_moment) = surveyor_seconds.get(surveyor_index) else {
        return 0.0;
    };
    let surveyor_head = surveyor_seconds
        .partition_point(|surveyor_value| *surveyor_value <= surveyor_moment - SURVEYOR_SLOPE_SPAN)
        .saturating_sub(1);
    let surveyor_tail = surveyor_seconds
        .partition_point(|surveyor_value| *surveyor_value < surveyor_moment + SURVEYOR_SLOPE_SPAN)
        .min(surveyor_seconds.len().saturating_sub(1));
    let (
        Some(&surveyor_head_moment),
        Some(&surveyor_tail_moment),
        Some(&surveyor_head_value),
        Some(&surveyor_tail_value),
    ) = (
        surveyor_seconds.get(surveyor_head),
        surveyor_seconds.get(surveyor_tail),
        surveyor_curve.get(surveyor_head),
        surveyor_curve.get(surveyor_tail),
    )
    else {
        return 0.0;
    };
    let surveyor_gap = surveyor_tail_moment - surveyor_head_moment;
    if surveyor_gap > 0.0 {
        (surveyor_tail_value - surveyor_head_value) * surveyor_gap.recip()
    } else {
        0.0
    }
}

fn surveyor_median_read(surveyor_slice: &[SurveyorSample]) -> f64 {
    let mut surveyor_value_list: Vec<f64> = surveyor_slice
        .iter()
        .map(|surveyor_sample| surveyor_sample.surveyor_sample_value)
        .collect();
    surveyor_value_list.sort_by(f64::total_cmp);
    let surveyor_midpoint = surveyor_value_list.len() >> 1;
    if (surveyor_value_list.len() & 1) == 1 {
        surveyor_value_list
            .get(surveyor_midpoint)
            .copied()
            .unwrap_or(0.0)
    } else {
        match (
            surveyor_value_list.get(surveyor_midpoint.saturating_sub(1)),
            surveyor_value_list.get(surveyor_midpoint),
        ) {
            (Some(&surveyor_head), Some(&surveyor_tail)) => (surveyor_head + surveyor_tail) * 0.5,
            _ => 0.0,
        }
    }
}
