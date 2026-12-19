use alloc::{string::String, vec::Vec};

use cadroue_application::vault::contract::{VaultDetectorEntry, VaultDetectorSetting};
use cadroue_application::watchman::contract::{
    WatchmanLuminanceMode, WatchmanMetricMode, WatchmanPiece as WatchmanUnitPiece,
    WatchmanStage as WatchmanUnitStage, WatchmanStillnessMode,
};

use crate::cantle::contract::{CANTLE_PALETTE_COUNT, CantlePiece};

use super::contract::WatchmanSetting;

const WATCHMAN_STAGE_TABLE: [(&str, i32); 7] = [
    ("blank", 0),
    ("scene", 1),
    ("still", 2),
    ("luminance", 3),
    ("silence", 4),
    ("reducedvolume", 5),
    ("fade", 6),
];

pub(super) fn watchman_kind_parse(watchman_stage: &str) -> Option<i32> {
    let watchman_stage = watchman_stage.trim();
    WATCHMAN_STAGE_TABLE
        .iter()
        .find(|(watchman_label, _)| watchman_stage.eq_ignore_ascii_case(watchman_label))
        .map(|&(_, watchman_kind)| watchman_kind)
}

pub(super) fn watchman_stage_parse(watchman_stage: &str) -> Option<Option<i32>> {
    if watchman_stage.trim().is_empty() {
        Some(None)
    } else {
        Some(Some(watchman_kind_parse(watchman_stage)?))
    }
}

pub(super) fn watchman_entry_read(watchman_entry: VaultDetectorEntry) -> Vec<WatchmanSetting> {
    watchman_entry
        .vault_detector_item
        .into_iter()
        .map(|watchman_setting| WatchmanSetting {
            watchman_setting_kind: watchman_setting.vault_setting_kind,
            watchman_setting_activation: watchman_setting.vault_setting_activation,
            watchman_setting_mode: watchman_setting.vault_setting_mode,
            watchman_setting_profile: watchman_setting.vault_setting_profile,
            watchman_setting_minimum: watchman_setting.vault_setting_minimum,
            watchman_setting_coverage: watchman_setting.vault_setting_coverage,
            watchman_setting_tolerance: watchman_setting.vault_setting_tolerance,
            watchman_setting_sensitivity: watchman_setting.vault_setting_sensitivity,
            watchman_setting_threshold: watchman_setting.vault_setting_threshold,
            watchman_setting_interval: watchman_setting.vault_setting_interval,
            watchman_setting_hue: watchman_setting.vault_setting_hue,
            watchman_setting_saturation: watchman_setting.vault_setting_saturation,
            watchman_setting_brightness: watchman_setting.vault_setting_brightness,
        })
        .collect()
}

pub(super) fn watchman_entry_build(watchman_settings: &[WatchmanSetting]) -> VaultDetectorEntry {
    VaultDetectorEntry {
        vault_detector_item: watchman_settings
            .iter()
            .map(|watchman_setting| VaultDetectorSetting {
                vault_setting_kind: watchman_setting.watchman_setting_kind,
                vault_setting_activation: watchman_setting.watchman_setting_activation,
                vault_setting_mode: watchman_setting.watchman_setting_mode,
                vault_setting_profile: watchman_setting.watchman_setting_profile.clone(),
                vault_setting_minimum: watchman_setting.watchman_setting_minimum,
                vault_setting_coverage: watchman_setting.watchman_setting_coverage,
                vault_setting_tolerance: watchman_setting.watchman_setting_tolerance,
                vault_setting_sensitivity: watchman_setting.watchman_setting_sensitivity,
                vault_setting_threshold: watchman_setting.watchman_setting_threshold,
                vault_setting_interval: watchman_setting.watchman_setting_interval,
                vault_setting_hue: watchman_setting.watchman_setting_hue,
                vault_setting_saturation: watchman_setting.watchman_setting_saturation,
                vault_setting_brightness: watchman_setting.watchman_setting_brightness,
            })
            .collect(),
    }
}

pub(super) fn watchman_stage_build(
    watchman_settings: &[WatchmanSetting],
) -> Vec<WatchmanUnitStage> {
    watchman_settings
        .iter()
        .filter(|watchman_setting| watchman_setting.watchman_setting_activation)
        .filter_map(watchman_stage_convert)
        .collect()
}

fn watchman_stage_convert(watchman_setting: &WatchmanSetting) -> Option<WatchmanUnitStage> {
    match watchman_setting.watchman_setting_kind {
        0 => Some(WatchmanUnitStage::WatchmanStageBlankness {
            watchman_stage_minimum: watchman_setting.watchman_setting_minimum,
            watchman_stage_coverage: watchman_setting.watchman_setting_coverage,
            watchman_stage_tolerance: watchman_setting.watchman_setting_tolerance,
            watchman_stage_matte: (watchman_setting.watchman_setting_mode == 1).then(|| {
                watchman_matte_convert(
                    watchman_setting.watchman_setting_hue,
                    watchman_setting.watchman_setting_saturation,
                    watchman_setting.watchman_setting_brightness,
                )
            }),
        }),
        1 => Some(WatchmanUnitStage::WatchmanStageScene {
            watchman_stage_sensitivity: watchman_setting.watchman_setting_sensitivity,
            watchman_stage_minimum: watchman_setting.watchman_setting_minimum,
        }),
        2 => Some(WatchmanUnitStage::WatchmanStageStillness {
            watchman_stage_tolerance: watchman_setting.watchman_setting_tolerance,
            watchman_stage_minimum: watchman_setting.watchman_setting_minimum,
            watchman_stage_mode: if watchman_setting
                .watchman_setting_profile
                .eq_ignore_ascii_case("treated")
            {
                WatchmanStillnessMode::WatchmanStillnessInclusion
            } else {
                WatchmanStillnessMode::WatchmanStillnessExclusion
            },
        }),
        3 => Some(WatchmanUnitStage::WatchmanStageLuminance {
            watchman_stage_threshold: watchman_setting.watchman_setting_threshold,
            watchman_stage_interval: watchman_setting.watchman_setting_interval,
            watchman_stage_minimum: watchman_setting.watchman_setting_minimum,
            watchman_stage_sampling: if watchman_setting
                .watchman_setting_profile
                .eq_ignore_ascii_case("completeness")
            {
                WatchmanLuminanceMode::WatchmanLuminanceCompleteness
            } else if watchman_setting
                .watchman_setting_profile
                .eq_ignore_ascii_case("acceleration")
            {
                WatchmanLuminanceMode::WatchmanLuminanceAcceleration
            } else {
                WatchmanLuminanceMode::WatchmanLuminanceStandard
            },
        }),
        4 => Some(WatchmanUnitStage::WatchmanStageSilence {
            watchman_stage_threshold: watchman_setting.watchman_setting_threshold,
            watchman_stage_minimum: watchman_setting.watchman_setting_minimum,
        }),
        5 => Some(WatchmanUnitStage::WatchmanStageVolume {
            watchman_stage_threshold: watchman_setting.watchman_setting_threshold,
            watchman_stage_interval: watchman_setting.watchman_setting_interval,
            watchman_stage_minimum: watchman_setting.watchman_setting_minimum,
            watchman_stage_metric: if watchman_setting
                .watchman_setting_profile
                .eq_ignore_ascii_case("rms")
            {
                WatchmanMetricMode::WatchmanMetricRms
            } else {
                WatchmanMetricMode::WatchmanMetricLufs
            },
        }),
        6 => Some(WatchmanUnitStage::WatchmanStageFade {
            watchman_stage_threshold: watchman_setting.watchman_setting_threshold,
            watchman_stage_interval: watchman_setting.watchman_setting_interval,
            watchman_stage_minimum: watchman_setting.watchman_setting_minimum,
            watchman_stage_edge: watchman_setting.watchman_setting_mode == 0,
        }),
        _ => None,
    }
}

fn watchman_matte_convert(
    watchman_hue: f64,
    watchman_saturation: f64,
    watchman_brightness: f64,
) -> [u8; 3] {
    let watchman_hue = ((watchman_hue % 360.0) + 360.0) % 360.0;
    let watchman_chroma = watchman_brightness * watchman_saturation;
    let watchman_sector = watchman_hue * (1.0 / 60.0);
    let watchman_offset = (watchman_sector % 2.0) - 1.0;
    let watchman_offset = watchman_chroma
        * (1.0
            - if watchman_offset < 0.0 {
                -watchman_offset
            } else {
                watchman_offset
            });
    let (watchman_red, watchman_green, watchman_blue) = if watchman_sector < 1.0 {
        (watchman_chroma, watchman_offset, 0.0)
    } else if watchman_sector < 2.0 {
        (watchman_offset, watchman_chroma, 0.0)
    } else if watchman_sector < 3.0 {
        (0.0, watchman_chroma, watchman_offset)
    } else if watchman_sector < 4.0 {
        (0.0, watchman_offset, watchman_chroma)
    } else if watchman_sector < 5.0 {
        (watchman_offset, 0.0, watchman_chroma)
    } else {
        (watchman_chroma, 0.0, watchman_offset)
    };
    let watchman_base = watchman_brightness - watchman_chroma;
    [
        ((watchman_red + watchman_base).clamp(0.0, 1.0) * 255.0) as u8,
        ((watchman_green + watchman_base).clamp(0.0, 1.0) * 255.0) as u8,
        ((watchman_blue + watchman_base).clamp(0.0, 1.0) * 255.0) as u8,
    ]
}

pub(super) fn watchman_pieces_convert(watchman_pieces: Vec<WatchmanUnitPiece>) -> Vec<CantlePiece> {
    watchman_pieces
        .into_iter()
        .enumerate()
        .map(|(watchman_index, watchman_piece)| CantlePiece {
            cantle_piece_identifier: (watchman_index as u64).saturating_add(1),
            cantle_piece_origin: watchman_piece.watchman_piece_origin,
            cantle_piece_end: watchman_piece.watchman_piece_end,
            cantle_piece_color: (watchman_index as u32)
                .checked_rem(CANTLE_PALETTE_COUNT)
                .unwrap_or(0),
            cantle_piece_name: String::new(),
            cantle_piece_prefix: String::new(),
            cantle_piece_suffix: String::new(),
            cantle_piece_concealment: watchman_piece.watchman_piece_concealment,
            cantle_piece_detection: watchman_piece.watchman_piece_detection,
        })
        .collect()
}
