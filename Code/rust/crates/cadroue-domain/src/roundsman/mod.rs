pub mod contract;

use alloc::string::String;

use crate::outfitter::{OutfitterEntrance, contract::OutfitterContract};
use crate::roundsman::contract::{
    ManifestEntry, ManifestFilterReading, RoundsmanCapability, RoundsmanContract, RoundsmanFeature,
    RoundsmanFinding, RoundsmanGroup, RoundsmanRow, RoundsmanState, TrialCase, TrialRefusal,
};

const ROUNDSMAN_CAPABILITIES: &[(RoundsmanGroup, RoundsmanFeature, &[&str])] = &[
    (
        RoundsmanGroup::RoundsmanGroupVideo,
        RoundsmanFeature::RoundsmanBrightness,
        &["eq"],
    ),
    (
        RoundsmanGroup::RoundsmanGroupVideo,
        RoundsmanFeature::RoundsmanContrast,
        &["eq"],
    ),
    (
        RoundsmanGroup::RoundsmanGroupVideo,
        RoundsmanFeature::RoundsmanGamma,
        &["eq"],
    ),
    (
        RoundsmanGroup::RoundsmanGroupVideo,
        RoundsmanFeature::RoundsmanSaturation,
        &["eq"],
    ),
    (
        RoundsmanGroup::RoundsmanGroupVideo,
        RoundsmanFeature::RoundsmanExposure,
        &["exposure", "scale", "format"],
    ),
    (
        RoundsmanGroup::RoundsmanGroupVideo,
        RoundsmanFeature::RoundsmanCurve,
        &["curves", "scale", "format"],
    ),
    (
        RoundsmanGroup::RoundsmanGroupVideo,
        RoundsmanFeature::RoundsmanBalance,
        &["colorcorrect", "scale", "format"],
    ),
    (
        RoundsmanGroup::RoundsmanGroupVideo,
        RoundsmanFeature::RoundsmanBalanceManual,
        &["colorchannelmixer", "scale", "format"],
    ),
    (
        RoundsmanGroup::RoundsmanGroupVideo,
        RoundsmanFeature::RoundsmanCrop,
        &["crop"],
    ),
    (
        RoundsmanGroup::RoundsmanGroupVideo,
        RoundsmanFeature::RoundsmanRotation,
        &["transpose"],
    ),
    (
        RoundsmanGroup::RoundsmanGroupVideo,
        RoundsmanFeature::RoundsmanFlip,
        &["hflip", "vflip"],
    ),
    (
        RoundsmanGroup::RoundsmanGroupVideo,
        RoundsmanFeature::RoundsmanScale,
        &["scale"],
    ),
    (
        RoundsmanGroup::RoundsmanGroupAudio,
        RoundsmanFeature::RoundsmanVolume,
        &["volume"],
    ),
    (
        RoundsmanGroup::RoundsmanGroupAudio,
        RoundsmanFeature::RoundsmanLoudness,
        &["loudnorm"],
    ),
    (
        RoundsmanGroup::RoundsmanGroupAudio,
        RoundsmanFeature::RoundsmanDynamics,
        &["dynaudnorm"],
    ),
    (
        RoundsmanGroup::RoundsmanGroupAudio,
        RoundsmanFeature::RoundsmanEqualizer,
        &["equalizer"],
    ),
    (
        RoundsmanGroup::RoundsmanGroupAudio,
        RoundsmanFeature::RoundsmanHighpass,
        &["highpass"],
    ),
    (
        RoundsmanGroup::RoundsmanGroupAudio,
        RoundsmanFeature::RoundsmanLowpass,
        &["lowpass"],
    ),
    (
        RoundsmanGroup::RoundsmanGroupAudio,
        RoundsmanFeature::RoundsmanNoise,
        &["afftdn"],
    ),
];

pub struct RoundsmanEntrance;

impl RoundsmanContract for RoundsmanEntrance {
    fn roundsman_case_resolve(
        roundsman_group: RoundsmanGroup,
        roundsman_encoder: Option<&str>,
    ) -> Result<TrialCase, TrialRefusal> {
        let roundsman_encoder = roundsman_encoder
            .map(str::trim)
            .filter(|trial_name| !trial_name.is_empty())
            .ok_or(TrialRefusal::TrialAbsence)?;
        let roundsman_name = match roundsman_group {
            RoundsmanGroup::RoundsmanGroupVideo => {
                OutfitterEntrance::outfitter_video_resolve(roundsman_encoder, "", &[])
                    .outfitter_video_name
            }
            RoundsmanGroup::RoundsmanGroupAudio => {
                OutfitterEntrance::outfitter_audio_resolve(roundsman_encoder, "")
                    .outfitter_audio_name
            }
        };
        if roundsman_name.is_empty()
            || roundsman_name.starts_with('-')
            || roundsman_name.chars().any(|trial_character| {
                trial_character.is_control() || trial_character.is_whitespace()
            })
        {
            return Err(TrialRefusal::TrialRejection);
        }
        Ok(TrialCase {
            trial_case_kind: roundsman_group,
            trial_case_family: None,
            trial_case_encoder: String::from(roundsman_encoder),
            trial_case_specification: roundsman_name,
        })
    }

    fn roundsman_case_check(
        roundsman_case: &TrialCase,
        roundsman_listing: &[ManifestEntry],
    ) -> Option<TrialCase> {
        let roundsman_entry = roundsman_listing.iter().find(|roundsman_entry| {
            roundsman_entry.manifest_entry_group == Some(roundsman_case.trial_case_kind)
                && roundsman_entry.manifest_entry_name == roundsman_case.trial_case_specification
        })?;
        Some(TrialCase {
            trial_case_family: roundsman_entry.manifest_entry_family.clone(),
            ..roundsman_case.clone()
        })
    }

    fn roundsman_finding_resolve(
        roundsman_version: Option<&str>,
        roundsman_filters: Option<&ManifestFilterReading>,
    ) -> RoundsmanFinding {
        let roundsman_names = roundsman_version
            .is_some_and(|roundsman_reading| !roundsman_reading.trim().is_empty())
            .then_some(roundsman_filters)
            .flatten()
            .and_then(|roundsman_reading| match roundsman_reading {
                ManifestFilterReading::ManifestFilterPresence(roundsman_names) => {
                    Some(roundsman_names.as_slice())
                }
                ManifestFilterReading::ManifestFilterAbsence => None,
            });
        let mut roundsman_shortfall = 0;
        let roundsman_rows = ROUNDSMAN_CAPABILITIES
            .iter()
            .map(
                |&(
                    roundsman_capability_group,
                    roundsman_capability_feature,
                    roundsman_capability_filters,
                )| {
                    let roundsman_readiness =
                        roundsman_names.is_some_and(|roundsman_listed_names| {
                            roundsman_capability_filters.iter().all(|roundsman_name| {
                                roundsman_listed_names.iter().any(|roundsman_listed_name| {
                                    roundsman_listed_name.eq_ignore_ascii_case(roundsman_name)
                                })
                            })
                        });
                    let roundsman_row_state = if roundsman_readiness {
                        RoundsmanState::RoundsmanStateReadiness
                    } else {
                        roundsman_shortfall += 1;
                        RoundsmanState::RoundsmanStateAbsence
                    };
                    RoundsmanRow {
                        roundsman_row_capability: RoundsmanCapability {
                            roundsman_capability_feature,
                            roundsman_capability_group,
                            roundsman_capability_filters,
                        },
                        roundsman_row_state,
                    }
                },
            )
            .collect();
        RoundsmanFinding {
            roundsman_finding_shortfall: roundsman_shortfall,
            roundsman_finding_rows: roundsman_rows,
        }
    }
}
