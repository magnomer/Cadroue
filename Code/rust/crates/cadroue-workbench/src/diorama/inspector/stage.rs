use cadroue_application::diorama::contract;
use cadroue_application::vault::contract::{
    VaultAudioRetention, VaultAudioStage, VaultAudioValue, VaultDetectorSetting, VaultStageKind,
};

use crate::covey::contract::{CoveyMatchMode, CoveyMode, CoveyNaming, CoveyPlan};
use crate::itinerary::contract::{
    ItineraryAudioRetention, ItineraryAudioStage, ItineraryAudioValue, ItineraryStageKind,
};
use crate::salve::contract::{SalvePersistence, SalvePersistenceSalvage, SalvePersistenceStage};
use crate::watchman::contract::{WatchmanPersistence, WatchmanSetting};

pub(super) fn diorama_fix_convert(
    diorama_unit_fix: contract::DioramaFixRetention,
) -> SalvePersistence {
    SalvePersistence {
        salve_persistence_stage: diorama_unit_fix
            .diorama_fix_stage
            .into_iter()
            .map(|diorama_item| SalvePersistenceStage {
                salve_persistence_kind: diorama_item.diorama_fix_kind,
                salve_persistence_repair: diorama_item.diorama_fix_repair,
            })
            .collect(),
        salve_persistence_salvage: diorama_unit_fix.diorama_fix_salvage.map(|diorama_item| {
            SalvePersistenceSalvage {
                salve_persistence_flag: diorama_item.diorama_fix_flag,
                salve_persistence_form: diorama_item.diorama_fix_form,
                salve_persistence_basis: diorama_item.diorama_fix_basis,
            }
        }),
    }
}

pub(super) fn diorama_fix_build(diorama_fix: &SalvePersistence) -> contract::DioramaFixRetention {
    contract::DioramaFixRetention {
        diorama_fix_stage: diorama_fix
            .salve_persistence_stage
            .iter()
            .map(|diorama_item| contract::DioramaFixStage {
                diorama_fix_kind: diorama_item.salve_persistence_kind.clone(),
                diorama_fix_repair: diorama_item.salve_persistence_repair,
            })
            .collect(),
        diorama_fix_salvage: diorama_fix
            .salve_persistence_salvage
            .as_ref()
            .map(|diorama_item| contract::DioramaFixSalvage {
                diorama_fix_flag: diorama_item.salve_persistence_flag,
                diorama_fix_form: diorama_item.salve_persistence_form.clone(),
                diorama_fix_basis: diorama_item.salve_persistence_basis.clone(),
            }),
    }
}

pub(super) fn diorama_audio_convert(
    diorama_unit_audio: VaultAudioRetention,
) -> ItineraryAudioRetention {
    ItineraryAudioRetention {
        itinerary_retention_stage: diorama_unit_audio
            .vault_retention_stage
            .into_iter()
            .map(diorama_stage_convert)
            .collect(),
        itinerary_retention_skip: diorama_unit_audio.vault_retention_skip,
        itinerary_retention_order: diorama_unit_audio
            .vault_retention_order
            .into_iter()
            .map(|diorama_kind| match diorama_kind {
                VaultStageKind::VaultStageHighpass => ItineraryStageKind::ItineraryStageHighpass,
                VaultStageKind::VaultStageLowpass => ItineraryStageKind::ItineraryStageLowpass,
                VaultStageKind::VaultStageNoise => ItineraryStageKind::ItineraryStageNoise,
                VaultStageKind::VaultStageEqualizer => ItineraryStageKind::ItineraryStageEqualizer,
                VaultStageKind::VaultStageVolume => ItineraryStageKind::ItineraryStageVolume,
                VaultStageKind::VaultStageLeveling => ItineraryStageKind::ItineraryStageLeveling,
            })
            .collect(),
    }
}

pub(super) fn diorama_audio_build(diorama_audio: &ItineraryAudioRetention) -> VaultAudioRetention {
    VaultAudioRetention {
        vault_retention_stage: diorama_audio
            .itinerary_retention_stage
            .iter()
            .map(diorama_stage_build)
            .collect(),
        vault_retention_skip: diorama_audio.itinerary_retention_skip,
        vault_retention_order: diorama_audio
            .itinerary_retention_order
            .iter()
            .map(|diorama_kind| match diorama_kind {
                ItineraryStageKind::ItineraryStageHighpass => VaultStageKind::VaultStageHighpass,
                ItineraryStageKind::ItineraryStageLowpass => VaultStageKind::VaultStageLowpass,
                ItineraryStageKind::ItineraryStageNoise => VaultStageKind::VaultStageNoise,
                ItineraryStageKind::ItineraryStageEqualizer => VaultStageKind::VaultStageEqualizer,
                ItineraryStageKind::ItineraryStageVolume => VaultStageKind::VaultStageVolume,
                ItineraryStageKind::ItineraryStageLeveling => VaultStageKind::VaultStageLeveling,
            })
            .collect(),
    }
}

pub(super) fn diorama_detector_convert(
    diorama_unit_detector: contract::DioramaDetectorRetention,
) -> WatchmanPersistence {
    WatchmanPersistence {
        watchman_persistence_items: diorama_unit_detector
            .diorama_detector_item
            .into_iter()
            .map(|diorama_item| WatchmanSetting {
                watchman_setting_kind: diorama_item.vault_setting_kind,
                watchman_setting_activation: diorama_item.vault_setting_activation,
                watchman_setting_mode: diorama_item.vault_setting_mode,
                watchman_setting_profile: diorama_item.vault_setting_profile,
                watchman_setting_minimum: diorama_item.vault_setting_minimum,
                watchman_setting_coverage: diorama_item.vault_setting_coverage,
                watchman_setting_tolerance: diorama_item.vault_setting_tolerance,
                watchman_setting_sensitivity: diorama_item.vault_setting_sensitivity,
                watchman_setting_threshold: diorama_item.vault_setting_threshold,
                watchman_setting_interval: diorama_item.vault_setting_interval,
                watchman_setting_hue: diorama_item.vault_setting_hue,
                watchman_setting_saturation: diorama_item.vault_setting_saturation,
                watchman_setting_brightness: diorama_item.vault_setting_brightness,
            })
            .collect(),
        watchman_persistence_flag: diorama_unit_detector.diorama_detector_flag,
    }
}

pub(super) fn diorama_detector_build(
    diorama_detector: &WatchmanPersistence,
) -> contract::DioramaDetectorRetention {
    contract::DioramaDetectorRetention {
        diorama_detector_item: diorama_detector
            .watchman_persistence_items
            .iter()
            .map(|diorama_item| VaultDetectorSetting {
                vault_setting_kind: diorama_item.watchman_setting_kind,
                vault_setting_activation: diorama_item.watchman_setting_activation,
                vault_setting_mode: diorama_item.watchman_setting_mode,
                vault_setting_profile: diorama_item.watchman_setting_profile.clone(),
                vault_setting_minimum: diorama_item.watchman_setting_minimum,
                vault_setting_coverage: diorama_item.watchman_setting_coverage,
                vault_setting_tolerance: diorama_item.watchman_setting_tolerance,
                vault_setting_sensitivity: diorama_item.watchman_setting_sensitivity,
                vault_setting_threshold: diorama_item.watchman_setting_threshold,
                vault_setting_interval: diorama_item.watchman_setting_interval,
                vault_setting_hue: diorama_item.watchman_setting_hue,
                vault_setting_saturation: diorama_item.watchman_setting_saturation,
                vault_setting_brightness: diorama_item.watchman_setting_brightness,
            })
            .collect(),
        diorama_detector_flag: diorama_detector.watchman_persistence_flag,
    }
}

pub(super) fn diorama_group_convert(
    diorama_unit_group: contract::DioramaGroupRetention,
) -> CoveyPlan {
    CoveyPlan {
        covey_plan_mode: if diorama_unit_group.diorama_group_mode == 1 {
            CoveyMode::CoveyModeAuto
        } else {
            CoveyMode::CoveyModeManual
        },
        covey_plan_criterion: if diorama_unit_group.diorama_group_criterion == 1 {
            CoveyMatchMode::CoveyLooseMode
        } else {
            CoveyMatchMode::CoveyStrictMode
        },
        covey_plan_naming: if diorama_unit_group.diorama_group_naming == 0 {
            CoveyNaming::CoveyFirstNaming
        } else {
            CoveyNaming::CoveyNamingBase
        },
    }
}

pub(super) fn diorama_group_build(diorama_group: CoveyPlan) -> contract::DioramaGroupRetention {
    contract::DioramaGroupRetention {
        diorama_group_mode: match diorama_group.covey_plan_mode {
            CoveyMode::CoveyModeManual => 0,
            CoveyMode::CoveyModeAuto => 1,
        },
        diorama_group_criterion: match diorama_group.covey_plan_criterion {
            CoveyMatchMode::CoveyStrictMode => 0,
            CoveyMatchMode::CoveyLooseMode => 1,
        },
        diorama_group_naming: match diorama_group.covey_plan_naming {
            CoveyNaming::CoveyFirstNaming => 0,
            CoveyNaming::CoveyNamingBase => 1,
        },
    }
}

fn diorama_stage_convert(diorama_stage: VaultAudioStage) -> ItineraryAudioStage {
    ItineraryAudioStage {
        itinerary_stage_activity: diorama_stage.vault_stage_activity,
        itinerary_stage_value: match diorama_stage.vault_stage_value {
            VaultAudioValue::VaultHighpassValue(diorama_value) => {
                ItineraryAudioValue::ItineraryHighpassValue(diorama_value)
            }
            VaultAudioValue::VaultLowpassValue(diorama_value) => {
                ItineraryAudioValue::ItineraryLowpassValue(diorama_value)
            }
            VaultAudioValue::VaultNoiseValue(diorama_value) => {
                ItineraryAudioValue::ItineraryNoiseValue(diorama_value)
            }
            VaultAudioValue::VaultEqualizerValue(diorama_value) => {
                ItineraryAudioValue::ItineraryEqualizerValue(diorama_value)
            }
            VaultAudioValue::VaultVolumeValue(diorama_value) => {
                ItineraryAudioValue::ItineraryVolumeValue(diorama_value)
            }
            VaultAudioValue::VaultLevelingValue(diorama_target, diorama_limit) => {
                ItineraryAudioValue::ItineraryLevelingValue(diorama_target, diorama_limit)
            }
        },
    }
}

fn diorama_stage_build(diorama_stage: &ItineraryAudioStage) -> VaultAudioStage {
    VaultAudioStage {
        vault_stage_activity: diorama_stage.itinerary_stage_activity,
        vault_stage_value: match &diorama_stage.itinerary_stage_value {
            ItineraryAudioValue::ItineraryHighpassValue(diorama_value) => {
                VaultAudioValue::VaultHighpassValue(*diorama_value)
            }
            ItineraryAudioValue::ItineraryLowpassValue(diorama_value) => {
                VaultAudioValue::VaultLowpassValue(*diorama_value)
            }
            ItineraryAudioValue::ItineraryNoiseValue(diorama_value) => {
                VaultAudioValue::VaultNoiseValue(*diorama_value)
            }
            ItineraryAudioValue::ItineraryEqualizerValue(diorama_value) => {
                VaultAudioValue::VaultEqualizerValue(diorama_value.clone())
            }
            ItineraryAudioValue::ItineraryVolumeValue(diorama_value) => {
                VaultAudioValue::VaultVolumeValue(*diorama_value)
            }
            ItineraryAudioValue::ItineraryLevelingValue(diorama_target, diorama_limit) => {
                VaultAudioValue::VaultLevelingValue(*diorama_target, *diorama_limit)
            }
        },
    }
}
