use cadroue_application::headcount::contract as application;
use cadroue_application::timekeeper::contract::TimekeeperMoment;

use crate::headcount::contract::{
    HeadcountBatch, HeadcountCondition, HeadcountEncoding, HeadcountExit, HeadcountFact,
    HeadcountFolio, HeadcountJob, HeadcountKeeper, HeadcountKind, HeadcountLine, HeadcountMeter,
    HeadcountPhase, HeadcountRate, HeadcountReading, HeadcountScale, HeadcountSheet, HeadcountSide,
};

const HEADCOUNT_SECOND_FACTOR: f64 = 1_000_000_000.0;

fn headcount_nanosecond_convert(headcount_value: f64) -> u128 {
    if !headcount_value.is_finite() || headcount_value < 0.0 {
        return 0;
    }
    let headcount_figure = headcount_value * HEADCOUNT_SECOND_FACTOR + 0.5;
    if !headcount_figure.is_finite() || headcount_figure >= u128::MAX as f64 {
        return 0;
    }
    headcount_figure as u128
}

pub(super) fn headcount_moment_convert(
    timekeeper_moment: TimekeeperMoment,
) -> application::HeadcountMoment {
    application::HeadcountMoment {
        headcount_moment_ticks: timekeeper_moment.timekeeper_moment_ticks,
        headcount_moment_offset: timekeeper_moment.timekeeper_moment_offset,
    }
}

pub(super) fn headcount_reading_convert(
    headcount_reading: application::HeadcountReading,
) -> HeadcountReading {
    HeadcountReading {
        headcount_reading_activity: headcount_reading.headcount_reading_activity,
        headcount_reading_order: headcount_reading.headcount_reading_order,
        headcount_reading_sheets: headcount_reading
            .headcount_reading_sheets
            .into_iter()
            .map(|headcount_sheet| HeadcountSheet {
                headcount_batch: headcount_sheet.headcount_batch,
                headcount_opening: headcount_sheet
                    .headcount_opening
                    .map(|headcount_moment| headcount_moment.headcount_moment_ticks),
                headcount_input_number: headcount_sheet.headcount_input_number,
                headcount_completion: headcount_sheet.headcount_completion,
                headcount_selection: headcount_sheet.headcount_selection,
                headcount_folios: headcount_sheet
                    .headcount_folios
                    .into_iter()
                    .map(|headcount_folio| HeadcountFolio {
                        headcount_name: headcount_folio.headcount_name,
                        headcount_lines: headcount_folio
                            .headcount_lines
                            .into_iter()
                            .map(headcount_line_convert)
                            .collect(),
                    })
                    .collect(),
            })
            .collect(),
    }
}

fn headcount_line_convert(headcount_line: application::HeadcountLine) -> HeadcountLine {
    HeadcountLine {
        headcount_identity: headcount_line.headcount_identity,
        headcount_kind: match headcount_line.headcount_kind {
            application::HeadcountKind::HeadcountKindDivision => {
                HeadcountKind::HeadcountKindDivision
            }
            application::HeadcountKind::HeadcountKindEdit => HeadcountKind::HeadcountKindEdit,
            application::HeadcountKind::HeadcountKindFix => HeadcountKind::HeadcountKindFix,
            application::HeadcountKind::HeadcountKindAudio => HeadcountKind::HeadcountKindAudio,
            application::HeadcountKind::HeadcountKindConversion => {
                HeadcountKind::HeadcountKindConversion
            }
            application::HeadcountKind::HeadcountKindCombination => {
                HeadcountKind::HeadcountKindCombination
            }
        },
        headcount_tab: headcount_line.headcount_tab,
        headcount_source_tab: headcount_line.headcount_source_tab,
        headcount_name: headcount_line.headcount_name,
        headcount_line_destination: headcount_line.headcount_line_destination,
        headcount_line_runner: headcount_line.headcount_line_runner,
        headcount_line_measurement: headcount_line.headcount_line_measurement,
        headcount_urgency: headcount_line.headcount_urgency,
        headcount_length: headcount_nanosecond_convert(headcount_line.headcount_length),
        headcount_fraction: headcount_line.headcount_fraction,
        headcount_condition: headcount_condition_convert(headcount_line.headcount_condition),
        headcount_keeper: headcount_keeper_convert(headcount_line.headcount_keeper),
        headcount_ratio: headcount_line.headcount_ratio,
        headcount_stage: headcount_line.headcount_stage,
        headcount_subject: headcount_line.headcount_subject,
        headcount_selection: headcount_line.headcount_selection,
    }
}

pub(super) fn headcount_job_convert(headcount_job: application::HeadcountJob) -> HeadcountJob {
    HeadcountJob {
        headcount_source: headcount_side_convert(headcount_job.headcount_source),
        headcount_output: headcount_side_convert(headcount_job.headcount_output),
        headcount_sound: headcount_job.headcount_sound,
        headcount_meter: headcount_meter_convert(headcount_job.headcount_meter),
        headcount_condition: headcount_condition_convert(headcount_job.headcount_condition),
        headcount_phase: match headcount_job.headcount_phase {
            application::HeadcountPhase::HeadcountPhaseAbsence => {
                HeadcountPhase::HeadcountPhaseAbsence
            }
            application::HeadcountPhase::HeadcountPhaseStartup => {
                HeadcountPhase::HeadcountPhaseStartup
            }
            application::HeadcountPhase::HeadcountPhaseEncoding => {
                HeadcountPhase::HeadcountPhaseEncoding
            }
        },
        headcount_keeper: headcount_keeper_convert(headcount_job.headcount_keeper),
        headcount_message: headcount_job.headcount_message,
        headcount_exit: headcount_job
            .headcount_exit
            .map(|headcount_exit| HeadcountExit {
                headcount_exit_code: headcount_exit.headcount_exit_code,
                headcount_exit_key: headcount_exit.headcount_exit_key,
                headcount_exit_symbol: headcount_exit.headcount_exit_symbol,
                headcount_exit_visibility: headcount_exit.headcount_exit_visibility,
            }),
        headcount_tab: headcount_job.headcount_tab,
        headcount_sources: headcount_job.headcount_sources,
        headcount_destination: headcount_job.headcount_destination,
        headcount_creation: headcount_job.headcount_creation.headcount_moment_ticks,
        headcount_onset: headcount_job
            .headcount_onset
            .map(|headcount_moment| headcount_moment.headcount_moment_ticks),
        headcount_terminus: headcount_job
            .headcount_terminus
            .map(|headcount_moment| headcount_moment.headcount_moment_ticks),
        headcount_attempt_number: headcount_job.headcount_attempt_number,
        headcount_urgency: headcount_job.headcount_urgency,
        headcount_video: headcount_encoding_convert(headcount_job.headcount_video),
        headcount_audio: headcount_encoding_convert(headcount_job.headcount_audio),
    }
}

pub(super) fn headcount_batch_convert(
    headcount_batch: application::HeadcountBatch,
) -> HeadcountBatch {
    HeadcountBatch {
        headcount_meter: headcount_meter_convert(headcount_batch.headcount_meter),
        headcount_source_total: headcount_batch.headcount_source_total,
        headcount_output_total: headcount_batch.headcount_output_total,
        headcount_sources: headcount_batch.headcount_sources,
        headcount_outputs: headcount_batch.headcount_outputs,
        headcount_completion_number: headcount_batch.headcount_completion_number,
    }
}

fn headcount_condition_convert(
    headcount_condition: application::HeadcountCondition,
) -> HeadcountCondition {
    use HeadcountCondition::*;

    match headcount_condition {
        application::HeadcountCondition::HeadcountPendingCondition => HeadcountPendingCondition,
        application::HeadcountCondition::HeadcountConditionRunning => HeadcountConditionRunning,
        application::HeadcountCondition::HeadcountConditionCompletion => {
            HeadcountConditionCompletion
        }
        application::HeadcountCondition::HeadcountConditionFailure => HeadcountConditionFailure,
        application::HeadcountCondition::HeadcountUnresolvedCondition => {
            HeadcountUnresolvedCondition
        }
        application::HeadcountCondition::HeadcountPartialCondition => HeadcountPartialCondition,
        application::HeadcountCondition::HeadcountConditionBlockage => HeadcountConditionBlockage,
        application::HeadcountCondition::HeadcountConditionCancellation => {
            HeadcountConditionCancellation
        }
    }
}

fn headcount_keeper_convert(headcount_keeper: application::HeadcountKeeper) -> HeadcountKeeper {
    use HeadcountKeeper::*;

    match headcount_keeper {
        application::HeadcountKeeper::HeadcountKeeperAbsence => HeadcountKeeperAbsence,
        application::HeadcountKeeper::HeadcountKeeperStation => HeadcountKeeperStation,
        application::HeadcountKeeper::HeadcountKeeperSibling => HeadcountKeeperSibling,
        application::HeadcountKeeper::HeadcountKeeperStranger => HeadcountKeeperStranger,
    }
}

fn headcount_meter_convert(headcount_meter: application::HeadcountMeter) -> HeadcountMeter {
    HeadcountMeter {
        headcount_span: headcount_meter.headcount_span,
        headcount_speed: headcount_meter.headcount_speed,
        headcount_ratio: headcount_meter.headcount_ratio,
    }
}

fn headcount_fact_convert<Source, Target>(
    headcount_fact: application::HeadcountFact<Source>,
    headcount_action: impl FnOnce(Source) -> Target,
) -> HeadcountFact<Target> {
    match headcount_fact {
        application::HeadcountFact::HeadcountFactValue(headcount_value) => {
            HeadcountFact::HeadcountFactValue(headcount_action(headcount_value))
        }
        application::HeadcountFact::HeadcountFactMeasurement => {
            HeadcountFact::HeadcountFactMeasurement
        }
        application::HeadcountFact::HeadcountFactAbsence => HeadcountFact::HeadcountFactAbsence,
    }
}

fn headcount_side_convert(headcount_side: application::HeadcountSide) -> HeadcountSide {
    HeadcountSide {
        headcount_size: headcount_fact_convert(headcount_side.headcount_size, |headcount_value| {
            headcount_value
        }),
        headcount_scale: headcount_fact_convert(
            headcount_side.headcount_scale,
            |headcount_scale| match headcount_scale {
                application::HeadcountScale::HeadcountScaleMedia(
                    headcount_width,
                    headcount_height,
                ) => HeadcountScale::HeadcountScaleMedia(headcount_width, headcount_height),
                application::HeadcountScale::HeadcountScaleSetting(headcount_value) => {
                    HeadcountScale::HeadcountScaleSetting(headcount_value)
                }
                application::HeadcountScale::HeadcountScaleSound => {
                    HeadcountScale::HeadcountScaleSound
                }
            },
        ),
        headcount_rate: headcount_fact_convert(headcount_side.headcount_rate, |headcount_rate| {
            match headcount_rate {
                application::HeadcountRate::HeadcountRateMedia(headcount_value) => {
                    HeadcountRate::HeadcountRateMedia(headcount_value)
                }
                application::HeadcountRate::HeadcountRateSetting(headcount_value) => {
                    HeadcountRate::HeadcountRateSetting(headcount_value)
                }
                application::HeadcountRate::HeadcountRateSound => HeadcountRate::HeadcountRateSound,
            }
        }),
        headcount_keyframe: headcount_fact_convert(
            headcount_side.headcount_keyframe,
            |headcount_value| headcount_value,
        ),
        headcount_duration: headcount_fact_convert(
            headcount_side.headcount_duration,
            |headcount_value| headcount_value,
        ),
        headcount_loudness: headcount_fact_convert(
            headcount_side.headcount_loudness,
            |headcount_value| headcount_value,
        ),
        headcount_coding: headcount_side.headcount_coding,
        headcount_bitrate: headcount_side.headcount_bitrate,
        headcount_samplerate: headcount_side.headcount_samplerate,
        headcount_extension: headcount_side.headcount_extension,
    }
}

fn headcount_encoding_convert(
    headcount_encoding: application::HeadcountEncoding,
) -> HeadcountEncoding {
    HeadcountEncoding {
        headcount_mode: headcount_encoding.headcount_mode,
        headcount_stream: headcount_encoding.headcount_stream,
        headcount_conversion: headcount_encoding.headcount_conversion,
        headcount_encoder: headcount_encoding.headcount_encoder,
        headcount_control: headcount_encoding.headcount_control,
        headcount_quality: headcount_encoding.headcount_quality,
        headcount_speed: headcount_encoding.headcount_speed,
        headcount_pixel: headcount_encoding.headcount_pixel,
        headcount_extras: headcount_encoding.headcount_extras,
        headcount_samplerate: headcount_encoding.headcount_samplerate,
        headcount_channels: headcount_encoding.headcount_channels,
    }
}
