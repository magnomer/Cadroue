use alloc::{string::String, sync::Arc};

use cadroue_application::marshal::contract::{MarshalAnswer, MarshalWake};
use cadroue_application::roundsman::contract as roundsman_source;

use super::contract::{
    RoundsmanCaseAnswer, RoundsmanCaseCompletion, RoundsmanCaseEvidence, RoundsmanCaseRefusal,
    RoundsmanCaseResult, RoundsmanCaseRow, RoundsmanCaseStream, RoundsmanCompletion,
    RoundsmanFeature, RoundsmanFinding, RoundsmanGroup, RoundsmanLocation, RoundsmanReading,
    RoundsmanReport, RoundsmanRow, RoundsmanSettlement, RoundsmanState, RoundsmanWake,
};

pub(super) fn roundsman_wake_build(
    roundsman_wake: &Option<RoundsmanWake>,
    roundsman_serial: u64,
    roundsman_case_revision: Option<u64>,
) -> Option<MarshalWake<roundsman_source::RoundsmanReport>> {
    roundsman_wake.as_ref().map(|roundsman_wake| {
        let roundsman_wake = Arc::clone(roundsman_wake);
        Arc::new(move |_roundsman_token, roundsman_answer| {
            roundsman_wake(
                roundsman_serial,
                roundsman_answer_convert(roundsman_answer, roundsman_case_revision),
            );
        }) as MarshalWake<roundsman_source::RoundsmanReport>
    })
}

pub(super) fn roundsman_group_convert(
    roundsman_stream: RoundsmanCaseStream,
) -> roundsman_source::RoundsmanGroup {
    match roundsman_stream {
        RoundsmanCaseStream::RoundsmanCasePicture => {
            roundsman_source::RoundsmanGroup::RoundsmanGroupVideo
        }
        RoundsmanCaseStream::RoundsmanCaseSound => {
            roundsman_source::RoundsmanGroup::RoundsmanGroupAudio
        }
    }
}

pub(super) fn roundsman_settlement_convert(
    roundsman_settlement: roundsman_source::RoundsmanSettlement,
) -> RoundsmanSettlement {
    RoundsmanSettlement {
        roundsman_settlement_reading: RoundsmanReading {
            roundsman_reading_revision: roundsman_settlement
                .roundsman_settlement_reading
                .roundsman_reading_revision,
            roundsman_reading_location: roundsman_location_convert(
                roundsman_settlement
                    .roundsman_settlement_reading
                    .roundsman_reading_location,
            ),
            roundsman_reading_finding: roundsman_finding_convert(
                roundsman_settlement
                    .roundsman_settlement_reading
                    .roundsman_reading_finding,
            ),
        },
        roundsman_settlement_completion: roundsman_settlement.roundsman_settlement_completion,
    }
}

pub(super) fn roundsman_answer_convert(
    roundsman_answer: MarshalAnswer<roundsman_source::RoundsmanReport>,
    roundsman_case_revision: Option<u64>,
) -> RoundsmanReport {
    match roundsman_answer {
        MarshalAnswer::MarshalAnswerCancellation => match roundsman_case_revision {
            Some(roundsman_revision) => {
                RoundsmanReport::RoundsmanCaseNotice(RoundsmanCaseCompletion {
                    roundsman_completion_cancellation: true,
                    roundsman_completion_result: Some(RoundsmanCaseResult {
                        roundsman_result_revision: roundsman_revision,
                        roundsman_result_answer: Err(
                            RoundsmanCaseRefusal::RoundsmanCaseCancellation,
                        ),
                    }),
                })
            }
            None => RoundsmanReport::RoundsmanProbeNotice(RoundsmanCompletion {
                roundsman_completion_cancellation: true,
                roundsman_completion_result: Err(
                    roundsman_source::RoundsmanRefusal::RoundsmanRefusalCancellation,
                ),
            }),
        },
        MarshalAnswer::MarshalAnswerPanic => match roundsman_case_revision {
            Some(roundsman_revision) => {
                RoundsmanReport::RoundsmanCaseNotice(RoundsmanCaseCompletion {
                    roundsman_completion_cancellation: false,
                    roundsman_completion_result: Some(RoundsmanCaseResult {
                        roundsman_result_revision: roundsman_revision,
                        roundsman_result_answer: Err(RoundsmanCaseRefusal::RoundsmanCaseExecution(
                            String::from("Encoder probe worker panicked."),
                        )),
                    }),
                })
            }
            None => RoundsmanReport::RoundsmanProbeNotice(RoundsmanCompletion {
                roundsman_completion_cancellation: false,
                roundsman_completion_result: Err(
                    roundsman_source::RoundsmanRefusal::RoundsmanRefusalDrift,
                ),
            }),
        },
        MarshalAnswer::MarshalAnswerValue(roundsman_report) => match roundsman_report {
            roundsman_source::RoundsmanReport::RoundsmanProbeNotice(roundsman_result) => {
                RoundsmanReport::RoundsmanProbeNotice(RoundsmanCompletion {
                    roundsman_completion_cancellation: false,
                    roundsman_completion_result: roundsman_result.map(roundsman_settlement_convert),
                })
            }
            roundsman_source::RoundsmanReport::RoundsmanCaseNotice {
                roundsman_notice_revision,
                roundsman_notice_answer,
            } => RoundsmanReport::RoundsmanCaseNotice(RoundsmanCaseCompletion {
                roundsman_completion_cancellation: false,
                roundsman_completion_result: Some(RoundsmanCaseResult {
                    roundsman_result_revision: roundsman_notice_revision,
                    roundsman_result_answer: roundsman_notice_answer
                        .map(roundsman_case_convert)
                        .map_err(roundsman_refusal_convert),
                }),
            }),
        },
    }
}

fn roundsman_case_convert(
    roundsman_answer: roundsman_source::RoundsmanAnswer,
) -> RoundsmanCaseAnswer {
    RoundsmanCaseAnswer {
        roundsman_answer_rows: roundsman_answer
            .roundsman_answer_rows
            .into_iter()
            .map(roundsman_row_convert)
            .collect(),
        roundsman_answer_evidence: RoundsmanCaseEvidence {
            roundsman_evidence_volume: roundsman_answer
                .roundsman_answer_evidence
                .roundsman_evidence_volume,
            roundsman_evidence_file: roundsman_answer
                .roundsman_answer_evidence
                .roundsman_evidence_file,
            roundsman_evidence_revision: roundsman_answer
                .roundsman_answer_evidence
                .roundsman_evidence_revision,
        },
    }
}

fn roundsman_row_convert(roundsman_row: roundsman_source::RoundsmanCaseRow) -> RoundsmanCaseRow {
    RoundsmanCaseRow {
        roundsman_row_family: roundsman_row.roundsman_case_family.unwrap_or_default(),
        roundsman_row_encoder: roundsman_row.roundsman_case_encoder,
        roundsman_row_success: roundsman_row.roundsman_case_success,
        roundsman_row_detail: roundsman_row.roundsman_case_detail.unwrap_or_default(),
    }
}

fn roundsman_refusal_convert(
    roundsman_refusal: roundsman_source::RoundsmanOperationRefusal,
) -> RoundsmanCaseRefusal {
    match roundsman_refusal {
        roundsman_source::RoundsmanOperationRefusal::RoundsmanOperationAbsence => {
            RoundsmanCaseRefusal::RoundsmanCaseUnavailability(String::from(
                "FFmpeg folder is unavailable.",
            ))
        }
        roundsman_source::RoundsmanOperationRefusal::RoundsmanOperationRejection => {
            RoundsmanCaseRefusal::RoundsmanCaseExecution(String::from("Encoder name is invalid."))
        }
        roundsman_source::RoundsmanOperationRefusal::RoundsmanOperationUnavailability(
            roundsman_detail,
            _,
        ) => RoundsmanCaseRefusal::RoundsmanCaseUnavailability(roundsman_detail),
        roundsman_source::RoundsmanOperationRefusal::RoundsmanOperationExecution(
            roundsman_detail,
            _,
        ) => RoundsmanCaseRefusal::RoundsmanCaseExecution(roundsman_detail),
        roundsman_source::RoundsmanOperationRefusal::RoundsmanOperationCancellation => {
            RoundsmanCaseRefusal::RoundsmanCaseCancellation
        }
        roundsman_source::RoundsmanOperationRefusal::RoundsmanOperationDrift => {
            RoundsmanCaseRefusal::RoundsmanCaseDrift
        }
    }
}

fn roundsman_location_convert(
    roundsman_location: roundsman_source::RoundsmanLocation,
) -> RoundsmanLocation {
    match roundsman_location {
        roundsman_source::RoundsmanLocation::RoundsmanLocationFolder(roundsman_folder) => {
            RoundsmanLocation::RoundsmanLocationFolder(roundsman_folder)
        }
        roundsman_source::RoundsmanLocation::RoundsmanLocationSearch => {
            RoundsmanLocation::RoundsmanLocationSearch
        }
    }
}

fn roundsman_finding_convert(
    roundsman_finding: roundsman_source::RoundsmanFinding,
) -> RoundsmanFinding {
    RoundsmanFinding {
        roundsman_finding_shortfall: roundsman_finding.roundsman_finding_shortfall,
        roundsman_finding_rows: roundsman_finding
            .roundsman_finding_rows
            .into_iter()
            .map(roundsman_item_convert)
            .collect(),
    }
}

fn roundsman_item_convert(roundsman_row: roundsman_source::RoundsmanRow) -> RoundsmanRow {
    RoundsmanRow {
        roundsman_row_feature: roundsman_feature_convert(
            roundsman_row
                .roundsman_row_capability
                .roundsman_capability_feature,
        ),
        roundsman_row_group: roundsman_stream_convert(
            roundsman_row
                .roundsman_row_capability
                .roundsman_capability_group,
        ),
        roundsman_row_filters: roundsman_row
            .roundsman_row_capability
            .roundsman_capability_filters
            .iter()
            .map(|roundsman_word| String::from(*roundsman_word))
            .collect(),
        roundsman_row_state: roundsman_state_convert(roundsman_row.roundsman_row_state),
    }
}

fn roundsman_stream_convert(roundsman_group: roundsman_source::RoundsmanGroup) -> RoundsmanGroup {
    match roundsman_group {
        roundsman_source::RoundsmanGroup::RoundsmanGroupVideo => {
            RoundsmanGroup::RoundsmanGroupVideo
        }
        roundsman_source::RoundsmanGroup::RoundsmanGroupAudio => {
            RoundsmanGroup::RoundsmanGroupAudio
        }
    }
}

fn roundsman_state_convert(roundsman_state: roundsman_source::RoundsmanState) -> RoundsmanState {
    match roundsman_state {
        roundsman_source::RoundsmanState::RoundsmanStateProbe => {
            RoundsmanState::RoundsmanStateProbe
        }
        roundsman_source::RoundsmanState::RoundsmanStateReadiness => {
            RoundsmanState::RoundsmanStateReadiness
        }
        roundsman_source::RoundsmanState::RoundsmanStateAbsence => {
            RoundsmanState::RoundsmanStateAbsence
        }
    }
}

fn roundsman_feature_convert(
    roundsman_feature: roundsman_source::RoundsmanFeature,
) -> RoundsmanFeature {
    use RoundsmanFeature::*;

    match roundsman_feature {
        roundsman_source::RoundsmanFeature::RoundsmanBrightness => RoundsmanBrightness,
        roundsman_source::RoundsmanFeature::RoundsmanContrast => RoundsmanContrast,
        roundsman_source::RoundsmanFeature::RoundsmanGamma => RoundsmanGamma,
        roundsman_source::RoundsmanFeature::RoundsmanSaturation => RoundsmanSaturation,
        roundsman_source::RoundsmanFeature::RoundsmanExposure => RoundsmanExposure,
        roundsman_source::RoundsmanFeature::RoundsmanCurve => RoundsmanCurve,
        roundsman_source::RoundsmanFeature::RoundsmanBalance => RoundsmanBalance,
        roundsman_source::RoundsmanFeature::RoundsmanBalanceManual => RoundsmanBalanceManual,
        roundsman_source::RoundsmanFeature::RoundsmanCrop => RoundsmanCrop,
        roundsman_source::RoundsmanFeature::RoundsmanRotation => RoundsmanRotation,
        roundsman_source::RoundsmanFeature::RoundsmanFlip => RoundsmanFlip,
        roundsman_source::RoundsmanFeature::RoundsmanScale => RoundsmanScale,
        roundsman_source::RoundsmanFeature::RoundsmanVolume => RoundsmanVolume,
        roundsman_source::RoundsmanFeature::RoundsmanLoudness => RoundsmanLoudness,
        roundsman_source::RoundsmanFeature::RoundsmanDynamics => RoundsmanDynamics,
        roundsman_source::RoundsmanFeature::RoundsmanEqualizer => RoundsmanEqualizer,
        roundsman_source::RoundsmanFeature::RoundsmanHighpass => RoundsmanHighpass,
        roundsman_source::RoundsmanFeature::RoundsmanLowpass => RoundsmanLowpass,
        roundsman_source::RoundsmanFeature::RoundsmanNoise => RoundsmanNoise,
    }
}
