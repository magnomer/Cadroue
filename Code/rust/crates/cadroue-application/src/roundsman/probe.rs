use alloc::{string::String, vec::Vec};

use cadroue_domain::roundsman::contract as roundsman_source;
use cadroue_domain::roundsman::contract::{
    ManifestEvidence, ManifestFilterReading, ManifestLocation, ManifestOperationOrder,
    ManifestRefusal, TrialCase, TrialRow,
};

use super::contract::{
    RoundsmanCapability, RoundsmanCaseRow, RoundsmanEvidence, RoundsmanFeature, RoundsmanFinding,
    RoundsmanGroup, RoundsmanLocation, RoundsmanOperationRefusal, RoundsmanReading, RoundsmanRow,
    RoundsmanSettlement, RoundsmanState,
};

const ROUNDSMAN_ENCODER_NAME: &str = "ffmpeg";

pub(super) fn roundsman_order_build(
    roundsman_folder: &str,
    roundsman_filters: bool,
    roundsman_trials: Vec<TrialCase>,
) -> ManifestOperationOrder {
    ManifestOperationOrder {
        manifest_operation_folder: String::from(roundsman_folder.trim()),
        manifest_operation_name: String::from(ROUNDSMAN_ENCODER_NAME),
        manifest_operation_filters: roundsman_filters,
        manifest_operation_trials: roundsman_trials,
    }
}

pub(super) fn roundsman_case_convert(
    roundsman_group: RoundsmanGroup,
) -> roundsman_source::RoundsmanGroup {
    match roundsman_group {
        RoundsmanGroup::RoundsmanGroupVideo => {
            roundsman_source::RoundsmanGroup::RoundsmanGroupVideo
        }
        RoundsmanGroup::RoundsmanGroupAudio => {
            roundsman_source::RoundsmanGroup::RoundsmanGroupAudio
        }
    }
}

pub(super) fn roundsman_row_convert(roundsman_row: TrialRow) -> RoundsmanCaseRow {
    RoundsmanCaseRow {
        roundsman_case_family: roundsman_row.trial_row_family,
        roundsman_case_encoder: roundsman_row.trial_row_encoder,
        roundsman_case_success: roundsman_row.trial_row_success,
        roundsman_case_detail: roundsman_row.trial_row_detail,
    }
}

pub(super) fn roundsman_location_convert(
    roundsman_location: ManifestLocation,
) -> RoundsmanLocation {
    match roundsman_location {
        ManifestLocation::ManifestLocationFolder(roundsman_folder) => {
            RoundsmanLocation::RoundsmanLocationFolder(roundsman_folder)
        }
        ManifestLocation::ManifestLocationSearch => RoundsmanLocation::RoundsmanLocationSearch,
    }
}

pub(super) fn roundsman_evidence_convert(
    roundsman_evidence: ManifestEvidence,
) -> RoundsmanEvidence {
    RoundsmanEvidence {
        roundsman_evidence_volume: roundsman_evidence.manifest_evidence_volume,
        roundsman_evidence_file: roundsman_evidence.manifest_evidence_file,
        roundsman_evidence_revision: roundsman_evidence.manifest_evidence_revision,
    }
}

pub(super) fn roundsman_refusal_convert(
    roundsman_refusal: ManifestRefusal,
) -> RoundsmanOperationRefusal {
    match roundsman_refusal {
        ManifestRefusal::ManifestUnavailabilityRefusal(roundsman_detail, roundsman_location) => {
            RoundsmanOperationRefusal::RoundsmanOperationUnavailability(
                roundsman_detail,
                roundsman_location_convert(roundsman_location),
            )
        }
        ManifestRefusal::ManifestRefusalExecution(roundsman_detail, roundsman_location) => {
            RoundsmanOperationRefusal::RoundsmanOperationExecution(
                roundsman_detail,
                roundsman_location_convert(roundsman_location),
            )
        }
        ManifestRefusal::ManifestCancellationRefusal => {
            RoundsmanOperationRefusal::RoundsmanOperationCancellation
        }
        ManifestRefusal::ManifestDriftRefusal => RoundsmanOperationRefusal::RoundsmanOperationDrift,
    }
}

pub(super) fn roundsman_settlement_create(
    roundsman_revision: Option<String>,
    roundsman_location: ManifestLocation,
    roundsman_finding: roundsman_source::RoundsmanFinding,
    roundsman_filters: Option<&ManifestFilterReading>,
) -> RoundsmanSettlement {
    RoundsmanSettlement {
        roundsman_settlement_reading: RoundsmanReading {
            roundsman_reading_revision: roundsman_revision,
            roundsman_reading_location: roundsman_location_convert(roundsman_location),
            roundsman_reading_finding: roundsman_finding_convert(roundsman_finding),
        },
        roundsman_settlement_completion: roundsman_filters.is_some(),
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
        roundsman_row_capability: RoundsmanCapability {
            roundsman_capability_feature: roundsman_feature_convert(
                roundsman_row
                    .roundsman_row_capability
                    .roundsman_capability_feature,
            ),
            roundsman_capability_group: roundsman_group_convert(
                roundsman_row
                    .roundsman_row_capability
                    .roundsman_capability_group,
            ),
            roundsman_capability_filters: roundsman_row
                .roundsman_row_capability
                .roundsman_capability_filters,
        },
        roundsman_row_state: roundsman_state_convert(roundsman_row.roundsman_row_state),
    }
}

fn roundsman_group_convert(roundsman_group: roundsman_source::RoundsmanGroup) -> RoundsmanGroup {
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
    use roundsman_source::RoundsmanFeature::*;
    match roundsman_feature {
        RoundsmanBrightness => RoundsmanFeature::RoundsmanBrightness,
        RoundsmanContrast => RoundsmanFeature::RoundsmanContrast,
        RoundsmanGamma => RoundsmanFeature::RoundsmanGamma,
        RoundsmanSaturation => RoundsmanFeature::RoundsmanSaturation,
        RoundsmanExposure => RoundsmanFeature::RoundsmanExposure,
        RoundsmanCurve => RoundsmanFeature::RoundsmanCurve,
        RoundsmanBalance => RoundsmanFeature::RoundsmanBalance,
        RoundsmanBalanceManual => RoundsmanFeature::RoundsmanBalanceManual,
        RoundsmanCrop => RoundsmanFeature::RoundsmanCrop,
        RoundsmanRotation => RoundsmanFeature::RoundsmanRotation,
        RoundsmanFlip => RoundsmanFeature::RoundsmanFlip,
        RoundsmanScale => RoundsmanFeature::RoundsmanScale,
        RoundsmanVolume => RoundsmanFeature::RoundsmanVolume,
        RoundsmanLoudness => RoundsmanFeature::RoundsmanLoudness,
        RoundsmanDynamics => RoundsmanFeature::RoundsmanDynamics,
        RoundsmanEqualizer => RoundsmanFeature::RoundsmanEqualizer,
        RoundsmanHighpass => RoundsmanFeature::RoundsmanHighpass,
        RoundsmanLowpass => RoundsmanFeature::RoundsmanLowpass,
        RoundsmanNoise => RoundsmanFeature::RoundsmanNoise,
    }
}
