use alloc::vec::Vec;

use crate::notary::contract::{NOTARY_NANOSECOND_SCALE, NOTARY_SECOND_SCALE};
use crate::surveyor::contract::{
    SurveyorBoundary, SurveyorFinding, SurveyorHarvest, SurveyorSample,
};
use crate::surveyor::fade;

const SURVEYOR_DIFFERENCE_MINIMUM: f64 = 1e-6;
const SURVEYOR_LUMINANCE_SCALE: f64 = 255.0 / 100.0;
const SURVEYOR_VOLUME_MINIMUM: f64 = -70.0;

pub(super) fn surveyor_sample_prepare(
    surveyor_samples: &mut [SurveyorSample],
) -> (Vec<f64>, Vec<f64>) {
    surveyor_samples.sort_by_key(|surveyor_sample| surveyor_sample.surveyor_sample_time);
    let surveyor_seconds: Vec<f64> = surveyor_samples
        .iter()
        .map(|surveyor_sample| surveyor_sample.surveyor_sample_time as f64 * NOTARY_SECOND_SCALE)
        .collect();
    let mut surveyor_prefix = Vec::with_capacity(surveyor_samples.len() + 1);
    let mut surveyor_total = 0.0;
    surveyor_prefix.push(surveyor_total);
    for surveyor_sample in surveyor_samples.iter() {
        surveyor_total += surveyor_sample.surveyor_sample_value;
        surveyor_prefix.push(surveyor_total);
    }
    (surveyor_seconds, surveyor_prefix)
}

pub(super) fn surveyor_finding_resolve(
    surveyor_findings: Vec<SurveyorFinding>,
    surveyor_duration: u128,
) -> SurveyorHarvest {
    let mut surveyor_harvest = SurveyorHarvest::default();
    for surveyor_finding in surveyor_findings {
        match surveyor_finding {
            SurveyorFinding::SurveyorFindingExclusion {
                surveyor_finding_ranges,
            } => surveyor_harvest
                .surveyor_harvest_exclusions
                .extend(surveyor_finding_ranges),
            SurveyorFinding::SurveyorFindingInclusion {
                surveyor_finding_ranges,
            } => surveyor_harvest
                .surveyor_harvest_inclusions
                .extend(surveyor_finding_ranges),
            SurveyorFinding::SurveyorFindingScene {
                surveyor_finding_times,
                surveyor_finding_minimum,
            } => {
                let surveyor_minimum = surveyor_span_resolve(surveyor_finding_minimum);
                surveyor_harvest.surveyor_harvest_boundaries.extend(
                    surveyor_finding_times
                        .into_iter()
                        .map(|surveyor_time| SurveyorBoundary {
                            surveyor_boundary_time: surveyor_time,
                            surveyor_boundary_minimum: surveyor_minimum,
                        }),
                );
            }
            SurveyorFinding::SurveyorFindingLuminance(mut surveyor_series) => {
                surveyor_series
                    .surveyor_samples
                    .retain(|surveyor_sample| surveyor_sample.surveyor_sample_value.is_finite());
                surveyor_harvest
                    .surveyor_harvest_boundaries
                    .extend(surveyor_boundary_resolve(
                        surveyor_series.surveyor_samples,
                        surveyor_series.surveyor_interval,
                        surveyor_series.surveyor_threshold * SURVEYOR_LUMINANCE_SCALE,
                        surveyor_series.surveyor_minimum,
                    ));
            }
            SurveyorFinding::SurveyorFindingVolume(surveyor_series) => {
                let surveyor_volume_samples: Vec<SurveyorSample> = surveyor_series
                    .surveyor_samples
                    .into_iter()
                    .filter_map(|surveyor_sample| {
                        let surveyor_value = if surveyor_sample.surveyor_sample_value.is_finite() {
                            surveyor_sample
                                .surveyor_sample_value
                                .max(SURVEYOR_VOLUME_MINIMUM)
                        } else if surveyor_sample.surveyor_sample_value == f64::NEG_INFINITY {
                            SURVEYOR_VOLUME_MINIMUM
                        } else {
                            return None;
                        };
                        Some(SurveyorSample {
                            surveyor_sample_time: surveyor_sample.surveyor_sample_time,
                            surveyor_sample_value: surveyor_value,
                        })
                    })
                    .collect();
                surveyor_harvest
                    .surveyor_harvest_boundaries
                    .extend(surveyor_boundary_resolve(
                        surveyor_volume_samples,
                        surveyor_series.surveyor_interval,
                        surveyor_series.surveyor_threshold,
                        surveyor_series.surveyor_minimum,
                    ));
            }
            SurveyorFinding::SurveyorFindingFade(surveyor_series, surveyor_edge) => {
                surveyor_harvest
                    .surveyor_harvest_exclusions
                    .extend(fade::surveyor_fade_resolve(
                        surveyor_series.surveyor_samples,
                        surveyor_series.surveyor_threshold * SURVEYOR_LUMINANCE_SCALE,
                        surveyor_series.surveyor_minimum,
                        surveyor_series.surveyor_interval,
                        surveyor_duration,
                        surveyor_edge,
                    ));
            }
        }
    }

    surveyor_harvest
}

fn surveyor_boundary_resolve(
    mut surveyor_samples: Vec<SurveyorSample>,
    surveyor_interval: f64,
    surveyor_threshold: f64,
    surveyor_minimum: f64,
) -> Vec<SurveyorBoundary> {
    if surveyor_samples.len() < 2 || !surveyor_interval.is_finite() || surveyor_interval <= 0.0 {
        return Vec::new();
    }

    let (surveyor_seconds, surveyor_prefix) = surveyor_sample_prepare(&mut surveyor_samples);
    let surveyor_gap = surveyor_span_resolve(surveyor_minimum);
    let mut surveyor_boundaries = Vec::new();
    let mut surveyor_last_time: Option<u128> = None;
    let mut surveyor_boundary_add = |surveyor_time: u128| {
        if surveyor_gap > 0
            && surveyor_last_time.is_some_and(|surveyor_previous_time| {
                surveyor_time.saturating_sub(surveyor_previous_time) < surveyor_gap
            })
        {
            return;
        }
        surveyor_boundaries.push(SurveyorBoundary {
            surveyor_boundary_time: surveyor_time,
            surveyor_boundary_minimum: surveyor_gap,
        });
        surveyor_last_time = Some(surveyor_time);
    };

    let mut surveyor_peak: Option<(u128, f64)> = None;
    for (surveyor_sample, surveyor_moment) in surveyor_samples
        .iter()
        .zip(surveyor_seconds.iter().copied())
    {
        let surveyor_difference = surveyor_mean_resolve(
            &surveyor_seconds,
            &surveyor_prefix,
            surveyor_moment - surveyor_interval,
            surveyor_moment,
        )
        .zip(surveyor_mean_resolve(
            &surveyor_seconds,
            &surveyor_prefix,
            surveyor_moment,
            surveyor_moment + surveyor_interval,
        ))
        .map(|(surveyor_before_mean, surveyor_after_mean)| {
            (surveyor_after_mean - surveyor_before_mean).abs()
        });
        match surveyor_difference {
            Some(surveyor_value)
                if surveyor_value > SURVEYOR_DIFFERENCE_MINIMUM
                    && surveyor_value >= surveyor_threshold =>
            {
                if surveyor_peak
                    .is_none_or(|(_, surveyor_peak_value)| surveyor_value > surveyor_peak_value)
                {
                    surveyor_peak = Some((surveyor_sample.surveyor_sample_time, surveyor_value));
                }
            }
            _ => {
                if let Some((surveyor_peak_time, _)) = surveyor_peak.take() {
                    surveyor_boundary_add(surveyor_peak_time);
                }
            }
        }
    }

    if let Some((surveyor_peak_time, _)) = surveyor_peak {
        surveyor_boundary_add(surveyor_peak_time);
    }

    surveyor_boundaries
}

fn surveyor_mean_resolve(
    surveyor_seconds: &[f64],
    surveyor_prefix: &[f64],
    surveyor_low_time: f64,
    surveyor_high_time: f64,
) -> Option<f64> {
    let surveyor_origin_index =
        surveyor_seconds.partition_point(|surveyor_time| *surveyor_time < surveyor_low_time);
    let surveyor_end_index =
        surveyor_seconds.partition_point(|surveyor_time| *surveyor_time < surveyor_high_time);
    if surveyor_end_index <= surveyor_origin_index {
        return None;
    }

    let surveyor_sum =
        surveyor_prefix.get(surveyor_end_index)? - surveyor_prefix.get(surveyor_origin_index)?;
    Some(surveyor_sum * ((surveyor_end_index - surveyor_origin_index) as f64).recip())
}

pub(super) fn surveyor_span_resolve(surveyor_seconds: f64) -> u128 {
    if surveyor_seconds.is_finite() && surveyor_seconds > 0.0 {
        (surveyor_seconds * NOTARY_NANOSECOND_SCALE) as u128
    } else {
        0
    }
}
