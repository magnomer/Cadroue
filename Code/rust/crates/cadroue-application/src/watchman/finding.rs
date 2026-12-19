use alloc::string::String;

use cadroue_domain::surveyor::contract::{
    CalibratorAxis, SurveyorFinding, SurveyorPiece, SurveyorRefusal, SurveyorSeries,
    WatchmanLuminanceMode as DomainLuminanceMode, WatchmanMetricMode as DomainMetricMode,
    WatchmanPass, WatchmanReading, WatchmanScanOrder,
};

use super::contract::{
    WatchmanAxis, WatchmanLuminanceMode, WatchmanMetricMode, WatchmanOrder, WatchmanPiece,
    WatchmanRefusal, WatchmanStage, WatchmanStillnessMode,
};

pub(super) fn watchman_order_build(watchman_order: &WatchmanOrder) -> WatchmanScanOrder {
    WatchmanScanOrder {
        watchman_order_encoder: watchman_order.watchman_order_encoder.clone(),
        watchman_order_path: watchman_order.watchman_order_path.clone(),
        watchman_order_duration: watchman_order.watchman_order_duration,
    }
}

pub(super) fn watchman_pass_build(
    watchman_stage: &WatchmanStage,
    watchman_threshold: f64,
) -> WatchmanPass {
    match *watchman_stage {
        WatchmanStage::WatchmanStageBlankness {
            watchman_stage_minimum,
            watchman_stage_coverage,
            watchman_stage_tolerance,
            watchman_stage_matte,
        } => WatchmanPass::WatchmanPassBlankness {
            watchman_pass_minimum: watchman_stage_minimum,
            watchman_pass_coverage: watchman_stage_coverage,
            watchman_pass_tolerance: watchman_stage_tolerance,
            watchman_pass_matte: watchman_stage_matte,
        },
        WatchmanStage::WatchmanStageScene { .. } => WatchmanPass::WatchmanPassScene {
            watchman_pass_threshold: watchman_threshold,
        },
        WatchmanStage::WatchmanStageStillness {
            watchman_stage_tolerance,
            watchman_stage_minimum,
            ..
        } => WatchmanPass::WatchmanPassStillness {
            watchman_pass_tolerance: watchman_stage_tolerance,
            watchman_pass_minimum: watchman_stage_minimum,
        },
        WatchmanStage::WatchmanStageLuminance {
            watchman_stage_sampling,
            ..
        } => WatchmanPass::WatchmanPassLuminance {
            watchman_pass_mode: match watchman_stage_sampling {
                WatchmanLuminanceMode::WatchmanLuminanceCompleteness => {
                    DomainLuminanceMode::WatchmanLuminanceCompleteness
                }
                WatchmanLuminanceMode::WatchmanLuminanceStandard => {
                    DomainLuminanceMode::WatchmanLuminanceStandard
                }
                WatchmanLuminanceMode::WatchmanLuminanceAcceleration => {
                    DomainLuminanceMode::WatchmanLuminanceAcceleration
                }
            },
        },
        WatchmanStage::WatchmanStageSilence {
            watchman_stage_threshold,
            watchman_stage_minimum,
        } => WatchmanPass::WatchmanPassSilence {
            watchman_pass_threshold: watchman_stage_threshold,
            watchman_pass_minimum: watchman_stage_minimum,
        },
        WatchmanStage::WatchmanStageVolume {
            watchman_stage_metric,
            ..
        } => WatchmanPass::WatchmanPassVolume {
            watchman_pass_metric: match watchman_stage_metric {
                WatchmanMetricMode::WatchmanMetricLufs => DomainMetricMode::WatchmanMetricLufs,
                WatchmanMetricMode::WatchmanMetricRms => DomainMetricMode::WatchmanMetricRms,
            },
        },
        WatchmanStage::WatchmanStageFade { .. } => WatchmanPass::WatchmanPassFade,
    }
}

pub(super) fn watchman_refusal_resolve(watchman_refusal: SurveyorRefusal) -> WatchmanRefusal {
    match watchman_refusal {
        SurveyorRefusal::SurveyorRefusalCeiling => WatchmanRefusal::WatchmanRefusalCeiling,
        _ => WatchmanRefusal::WatchmanRefusalFailure(String::from(
            "Detection result is out of range.",
        )),
    }
}

pub(super) fn watchman_finding_build(
    watchman_stage: &WatchmanStage,
    watchman_reading: WatchmanReading,
) -> Result<SurveyorFinding, WatchmanRefusal> {
    match (*watchman_stage, watchman_reading) {
        (
            WatchmanStage::WatchmanStageStillness {
                watchman_stage_mode: WatchmanStillnessMode::WatchmanStillnessInclusion,
                ..
            },
            WatchmanReading::WatchmanReadingRanges(surveyor_finding_ranges),
        ) => Ok(SurveyorFinding::SurveyorFindingInclusion {
            surveyor_finding_ranges,
        }),
        (
            WatchmanStage::WatchmanStageBlankness { .. }
            | WatchmanStage::WatchmanStageStillness {
                watchman_stage_mode: WatchmanStillnessMode::WatchmanStillnessExclusion,
                ..
            }
            | WatchmanStage::WatchmanStageSilence { .. },
            WatchmanReading::WatchmanReadingRanges(surveyor_finding_ranges),
        ) => Ok(SurveyorFinding::SurveyorFindingExclusion {
            surveyor_finding_ranges,
        }),
        (
            WatchmanStage::WatchmanStageScene {
                watchman_stage_minimum,
                ..
            },
            WatchmanReading::WatchmanReadingTimes(surveyor_finding_times),
        ) => Ok(SurveyorFinding::SurveyorFindingScene {
            surveyor_finding_times,
            surveyor_finding_minimum: watchman_stage_minimum,
        }),
        (
            WatchmanStage::WatchmanStageLuminance {
                watchman_stage_threshold,
                watchman_stage_interval,
                watchman_stage_minimum,
                ..
            }
            | WatchmanStage::WatchmanStageVolume {
                watchman_stage_threshold,
                watchman_stage_interval,
                watchman_stage_minimum,
                ..
            },
            WatchmanReading::WatchmanReadingSamples(surveyor_samples),
        ) => {
            let watchman_series = SurveyorSeries {
                surveyor_samples,
                surveyor_threshold: watchman_stage_threshold,
                surveyor_interval: watchman_stage_interval,
                surveyor_minimum: watchman_stage_minimum,
            };
            Ok(
                if matches!(watchman_stage, WatchmanStage::WatchmanStageLuminance { .. }) {
                    SurveyorFinding::SurveyorFindingLuminance(watchman_series)
                } else {
                    SurveyorFinding::SurveyorFindingVolume(watchman_series)
                },
            )
        }
        (
            WatchmanStage::WatchmanStageFade {
                watchman_stage_threshold,
                watchman_stage_interval,
                watchman_stage_minimum,
                watchman_stage_edge,
            },
            WatchmanReading::WatchmanReadingSamples(surveyor_samples),
        ) => Ok(SurveyorFinding::SurveyorFindingFade(
            SurveyorSeries {
                surveyor_samples,
                surveyor_threshold: watchman_stage_threshold,
                surveyor_interval: watchman_stage_interval,
                surveyor_minimum: watchman_stage_minimum,
            },
            watchman_stage_edge,
        )),
        _ => Err(WatchmanRefusal::WatchmanRefusalFailure(String::from(
            "Detection reading does not match stage.",
        ))),
    }
}

pub(super) fn watchman_piece_convert(watchman_piece: SurveyorPiece) -> WatchmanPiece {
    WatchmanPiece {
        watchman_piece_origin: watchman_piece.surveyor_piece_origin,
        watchman_piece_end: watchman_piece.surveyor_piece_end,
        watchman_piece_concealment: watchman_piece.surveyor_piece_concealment,
        watchman_piece_detection: watchman_piece.surveyor_piece_detection,
    }
}

pub(super) fn watchman_axis_convert(watchman_axis: WatchmanAxis) -> CalibratorAxis {
    match watchman_axis {
        WatchmanAxis::WatchmanSceneSensitivity => CalibratorAxis::CalibratorSceneSensitivity,
        WatchmanAxis::WatchmanSceneMinimum => CalibratorAxis::CalibratorSceneMinimum,
        WatchmanAxis::WatchmanStillnessTolerance => CalibratorAxis::CalibratorStillnessTolerance,
        WatchmanAxis::WatchmanStillnessMinimum => CalibratorAxis::CalibratorStillnessMinimum,
        WatchmanAxis::WatchmanLuminanceThreshold => CalibratorAxis::CalibratorLuminanceThreshold,
        WatchmanAxis::WatchmanLuminanceInterval => CalibratorAxis::CalibratorLuminanceInterval,
        WatchmanAxis::WatchmanLuminanceMinimum => CalibratorAxis::CalibratorLuminanceMinimum,
        WatchmanAxis::WatchmanSilenceThreshold => CalibratorAxis::CalibratorSilenceThreshold,
        WatchmanAxis::WatchmanSilenceMinimum => CalibratorAxis::CalibratorSilenceMinimum,
        WatchmanAxis::WatchmanVolumeThreshold => CalibratorAxis::CalibratorVolumeThreshold,
        WatchmanAxis::WatchmanVolumeInterval => CalibratorAxis::CalibratorVolumeInterval,
        WatchmanAxis::WatchmanVolumeMinimum => CalibratorAxis::CalibratorVolumeMinimum,
        WatchmanAxis::WatchmanBlanknessHue => CalibratorAxis::CalibratorBlanknessHue,
        WatchmanAxis::WatchmanBlanknessSaturation => CalibratorAxis::CalibratorBlanknessSaturation,
        WatchmanAxis::WatchmanBlanknessBrightness => CalibratorAxis::CalibratorBlanknessBrightness,
        WatchmanAxis::WatchmanBlanknessTolerance => CalibratorAxis::CalibratorBlanknessTolerance,
        WatchmanAxis::WatchmanBlanknessCoverage => CalibratorAxis::CalibratorBlanknessCoverage,
        WatchmanAxis::WatchmanBlanknessMinimum => CalibratorAxis::CalibratorBlanknessMinimum,
        WatchmanAxis::WatchmanFadeThreshold => CalibratorAxis::CalibratorFadeThreshold,
        WatchmanAxis::WatchmanFadeMinimum => CalibratorAxis::CalibratorFadeMinimum,
        WatchmanAxis::WatchmanFadeInterval => CalibratorAxis::CalibratorFadeInterval,
    }
}
