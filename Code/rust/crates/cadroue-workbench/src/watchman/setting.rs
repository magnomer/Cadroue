use alloc::{string::String, vec::Vec};

use cadroue_application::watchman::contract::WatchmanAxis;

use super::contract::{WatchmanEdit, WatchmanField, WatchmanReply, WatchmanSetting};

const WATCHMAN_STILL_PROFILES: &[&str] = &["raw", "treated"];
const WATCHMAN_LUMINANCE_PROFILES: &[&str] = &["standard", "completeness", "acceleration"];
const WATCHMAN_VOLUME_PROFILES: &[&str] = &["lufs", "rms"];

#[derive(Clone, Copy, Eq, PartialEq)]
#[allow(clippy::enum_variant_names)]
enum WatchmanSlot {
    WatchmanSlotMinimum,
    WatchmanSlotCoverage,
    WatchmanSlotTolerance,
    WatchmanSlotSensitivity,
    WatchmanSlotThreshold,
    WatchmanSlotInterval,
    WatchmanSlotHue,
    WatchmanSlotSaturation,
    WatchmanSlotBrightness,
}

#[derive(Clone, Copy)]
struct WatchmanSlotRule {
    watchman_slot_field: WatchmanSlot,
    watchman_slot_name: &'static str,
    watchman_slot_axis: WatchmanAxis,
    watchman_slot_visibility: bool,
}

const fn watchman_slot_build(
    watchman_slot_field: WatchmanSlot,
    watchman_slot_axis: WatchmanAxis,
) -> WatchmanSlotRule {
    let (watchman_slot_name, watchman_slot_visibility) = match watchman_slot_field {
        WatchmanSlot::WatchmanSlotMinimum => ("minimum", true),
        WatchmanSlot::WatchmanSlotCoverage => ("coverage", true),
        WatchmanSlot::WatchmanSlotTolerance => ("tolerance", true),
        WatchmanSlot::WatchmanSlotSensitivity => ("sensitivity", true),
        WatchmanSlot::WatchmanSlotThreshold => ("threshold", true),
        WatchmanSlot::WatchmanSlotInterval => ("interval", true),
        WatchmanSlot::WatchmanSlotHue => ("hue", false),
        WatchmanSlot::WatchmanSlotSaturation => ("saturation", false),
        WatchmanSlot::WatchmanSlotBrightness => ("brightness", false),
    };
    WatchmanSlotRule {
        watchman_slot_field,
        watchman_slot_name,
        watchman_slot_axis,
        watchman_slot_visibility,
    }
}

use WatchmanAxis::*;
use WatchmanSlot::*;

const WATCHMAN_BASE_SLOTS: &[WatchmanSlotRule] = &[
    watchman_slot_build(WatchmanSlotMinimum, WatchmanBlanknessMinimum),
    watchman_slot_build(WatchmanSlotCoverage, WatchmanBlanknessCoverage),
    watchman_slot_build(WatchmanSlotTolerance, WatchmanBlanknessTolerance),
    watchman_slot_build(WatchmanSlotSensitivity, WatchmanSceneSensitivity),
    watchman_slot_build(WatchmanSlotThreshold, WatchmanSilenceThreshold),
    watchman_slot_build(WatchmanSlotInterval, WatchmanLuminanceInterval),
    watchman_slot_build(WatchmanSlotHue, WatchmanBlanknessHue),
    watchman_slot_build(WatchmanSlotSaturation, WatchmanBlanknessSaturation),
    watchman_slot_build(WatchmanSlotBrightness, WatchmanBlanknessBrightness),
];

const WATCHMAN_KIND_SLOTS: &[&[WatchmanSlotRule]] = &[
    &[
        watchman_slot_build(WatchmanSlotMinimum, WatchmanBlanknessMinimum),
        watchman_slot_build(WatchmanSlotCoverage, WatchmanBlanknessCoverage),
        watchman_slot_build(WatchmanSlotTolerance, WatchmanBlanknessTolerance),
        watchman_slot_build(WatchmanSlotHue, WatchmanBlanknessHue),
        watchman_slot_build(WatchmanSlotSaturation, WatchmanBlanknessSaturation),
        watchman_slot_build(WatchmanSlotBrightness, WatchmanBlanknessBrightness),
    ],
    &[
        watchman_slot_build(WatchmanSlotSensitivity, WatchmanSceneSensitivity),
        watchman_slot_build(WatchmanSlotMinimum, WatchmanSceneMinimum),
    ],
    &[
        watchman_slot_build(WatchmanSlotTolerance, WatchmanStillnessTolerance),
        watchman_slot_build(WatchmanSlotMinimum, WatchmanStillnessMinimum),
    ],
    &[
        watchman_slot_build(WatchmanSlotThreshold, WatchmanLuminanceThreshold),
        watchman_slot_build(WatchmanSlotInterval, WatchmanLuminanceInterval),
        watchman_slot_build(WatchmanSlotMinimum, WatchmanLuminanceMinimum),
    ],
    &[
        watchman_slot_build(WatchmanSlotThreshold, WatchmanSilenceThreshold),
        watchman_slot_build(WatchmanSlotMinimum, WatchmanSilenceMinimum),
    ],
    &[
        watchman_slot_build(WatchmanSlotThreshold, WatchmanVolumeThreshold),
        watchman_slot_build(WatchmanSlotInterval, WatchmanVolumeInterval),
        watchman_slot_build(WatchmanSlotMinimum, WatchmanVolumeMinimum),
    ],
    &[
        watchman_slot_build(WatchmanSlotThreshold, WatchmanFadeThreshold),
        watchman_slot_build(WatchmanSlotMinimum, WatchmanFadeMinimum),
        watchman_slot_build(WatchmanSlotInterval, WatchmanFadeInterval),
    ],
];

fn watchman_slots_find(watchman_kind: i32) -> &'static [WatchmanSlotRule] {
    usize::try_from(watchman_kind)
        .ok()
        .and_then(|watchman_index| WATCHMAN_KIND_SLOTS.get(watchman_index))
        .copied()
        .unwrap_or(&[])
}

fn watchman_slot_read(watchman_setting: &WatchmanSetting, watchman_slot: WatchmanSlot) -> f64 {
    match watchman_slot {
        WatchmanSlot::WatchmanSlotMinimum => watchman_setting.watchman_setting_minimum,
        WatchmanSlot::WatchmanSlotCoverage => watchman_setting.watchman_setting_coverage,
        WatchmanSlot::WatchmanSlotTolerance => watchman_setting.watchman_setting_tolerance,
        WatchmanSlot::WatchmanSlotSensitivity => watchman_setting.watchman_setting_sensitivity,
        WatchmanSlot::WatchmanSlotThreshold => watchman_setting.watchman_setting_threshold,
        WatchmanSlot::WatchmanSlotInterval => watchman_setting.watchman_setting_interval,
        WatchmanSlot::WatchmanSlotHue => watchman_setting.watchman_setting_hue,
        WatchmanSlot::WatchmanSlotSaturation => watchman_setting.watchman_setting_saturation,
        WatchmanSlot::WatchmanSlotBrightness => watchman_setting.watchman_setting_brightness,
    }
}

fn watchman_slot_write(
    watchman_setting: &mut WatchmanSetting,
    watchman_slot: WatchmanSlot,
) -> &mut f64 {
    match watchman_slot {
        WatchmanSlot::WatchmanSlotMinimum => &mut watchman_setting.watchman_setting_minimum,
        WatchmanSlot::WatchmanSlotCoverage => &mut watchman_setting.watchman_setting_coverage,
        WatchmanSlot::WatchmanSlotTolerance => &mut watchman_setting.watchman_setting_tolerance,
        WatchmanSlot::WatchmanSlotSensitivity => &mut watchman_setting.watchman_setting_sensitivity,
        WatchmanSlot::WatchmanSlotThreshold => &mut watchman_setting.watchman_setting_threshold,
        WatchmanSlot::WatchmanSlotInterval => &mut watchman_setting.watchman_setting_interval,
        WatchmanSlot::WatchmanSlotHue => &mut watchman_setting.watchman_setting_hue,
        WatchmanSlot::WatchmanSlotSaturation => &mut watchman_setting.watchman_setting_saturation,
        WatchmanSlot::WatchmanSlotBrightness => &mut watchman_setting.watchman_setting_brightness,
    }
}

pub(super) fn watchman_defaults_create() -> Vec<WatchmanSetting> {
    (0..7).filter_map(watchman_setting_create).collect()
}

pub(super) fn watchman_setting_create(watchman_kind: i32) -> Option<WatchmanSetting> {
    let watchman_rules = watchman_slots_find(watchman_kind);
    if watchman_rules.is_empty() {
        return None;
    }
    let mut watchman_setting = WatchmanSetting {
        watchman_setting_kind: watchman_kind,
        watchman_setting_activation: false,
        watchman_setting_mode: 0,
        watchman_setting_profile: String::new(),
        watchman_setting_minimum: 0.0,
        watchman_setting_coverage: 0.0,
        watchman_setting_tolerance: 0.0,
        watchman_setting_sensitivity: 0.0,
        watchman_setting_threshold: 0.0,
        watchman_setting_interval: 0.0,
        watchman_setting_hue: 0.0,
        watchman_setting_saturation: 0.0,
        watchman_setting_brightness: 0.0,
    };
    for watchman_rule in watchman_rules {
        *watchman_slot_write(&mut watchman_setting, watchman_rule.watchman_slot_field) =
            super::watchman_bounds_read(watchman_rule.watchman_slot_axis).watchman_bounds_default;
    }
    if let Some(watchman_default) = watchman_tokens_read(&watchman_setting).first() {
        watchman_setting.watchman_setting_profile = String::from(*watchman_default);
    }
    Some(watchman_setting)
}

pub(super) fn watchman_setting_normalize(watchman_setting: &mut WatchmanSetting) {
    watchman_setting.watchman_setting_mode = watchman_setting.watchman_setting_mode.clamp(0, 1);
    let watchman_rules = watchman_slots_find(watchman_setting.watchman_setting_kind);
    for watchman_base in WATCHMAN_BASE_SLOTS {
        let watchman_rule = watchman_rules
            .iter()
            .find(|watchman_rule| {
                watchman_rule.watchman_slot_field == watchman_base.watchman_slot_field
            })
            .unwrap_or(watchman_base);
        let watchman_bounds = super::watchman_bounds_read(watchman_rule.watchman_slot_axis);
        let watchman_target =
            watchman_slot_write(watchman_setting, watchman_rule.watchman_slot_field);
        *watchman_target = watchman_value_clamp(
            *watchman_target,
            watchman_bounds.watchman_bounds_minimum,
            watchman_bounds.watchman_bounds_maximum,
            watchman_bounds.watchman_bounds_default,
        );
    }
    let watchman_tokens = watchman_tokens_read(watchman_setting);
    if !watchman_tokens.is_empty()
        && !watchman_tokens.iter().any(|watchman_token| {
            watchman_token.eq_ignore_ascii_case(&watchman_setting.watchman_setting_profile)
        })
        && let Some(watchman_default) = watchman_tokens.first()
    {
        watchman_setting.watchman_setting_profile = String::from(*watchman_default);
    }
}

pub(super) fn watchman_tokens_read(watchman_setting: &WatchmanSetting) -> &'static [&'static str] {
    match watchman_setting.watchman_setting_kind {
        2 => WATCHMAN_STILL_PROFILES,
        3 => WATCHMAN_LUMINANCE_PROFILES,
        5 => WATCHMAN_VOLUME_PROFILES,
        _ => &[],
    }
}

pub(super) fn watchman_profile_read(watchman_setting: &WatchmanSetting) -> Option<&'static str> {
    watchman_tokens_read(watchman_setting)
        .iter()
        .copied()
        .find(|watchman_token| {
            watchman_token.eq_ignore_ascii_case(&watchman_setting.watchman_setting_profile)
        })
}

pub(super) fn watchman_slots_read(watchman_setting: &WatchmanSetting) -> Vec<WatchmanField> {
    watchman_slots_find(watchman_setting.watchman_setting_kind)
        .iter()
        .filter(|watchman_rule| watchman_rule.watchman_slot_visibility)
        .map(|watchman_rule| {
            let watchman_bounds = super::watchman_bounds_read(watchman_rule.watchman_slot_axis);
            WatchmanField {
                watchman_field_name: watchman_rule.watchman_slot_name,
                watchman_field_value: watchman_slot_read(
                    watchman_setting,
                    watchman_rule.watchman_slot_field,
                ),
                watchman_field_minimum: watchman_bounds.watchman_bounds_minimum,
                watchman_field_maximum: watchman_bounds.watchman_bounds_maximum,
            }
        })
        .collect()
}

pub(super) fn watchman_edit_apply(
    watchman_setting: &mut WatchmanSetting,
    watchman_kind: i32,
    watchman_edit: WatchmanEdit<'_>,
) -> Option<WatchmanReply> {
    match watchman_edit {
        WatchmanEdit::WatchmanEditActivation(watchman_value) => {
            watchman_setting.watchman_setting_activation = watchman_value;
            Some(WatchmanReply::WatchmanAcceptance)
        }
        WatchmanEdit::WatchmanEditValue(watchman_slot, watchman_value) => {
            watchman_slot_set(watchman_setting, watchman_slot, watchman_value)
                .then_some(WatchmanReply::WatchmanAcceptance)
        }
        WatchmanEdit::WatchmanEditPayload(watchman_slot, watchman_payload) => {
            let watchman_value = watchman_payload_parse(watchman_payload)?;
            watchman_slot_set(watchman_setting, watchman_slot, Some(watchman_value))
                .then_some(WatchmanReply::WatchmanAcceptance)
        }
        WatchmanEdit::WatchmanEditOption(watchman_list, watchman_option) => {
            watchman_setting_select(watchman_setting, watchman_list, watchman_option)
                .then_some(WatchmanReply::WatchmanAcceptance)
        }
        WatchmanEdit::WatchmanEditColor(watchman_color) => {
            watchman_color_check(watchman_setting, watchman_kind, watchman_color).then(|| {
                let [watchman_hue, watchman_saturation, watchman_brightness] = watchman_color;
                for (watchman_slot, watchman_value) in [
                    ("hue", watchman_hue),
                    ("saturation", watchman_saturation),
                    ("brightness", watchman_brightness),
                ] {
                    watchman_slot_set(watchman_setting, watchman_slot, Some(watchman_value));
                }
                WatchmanReply::WatchmanAcceptance
            })
        }
    }
}

fn watchman_payload_parse(watchman_payload: &str) -> Option<f64> {
    watchman_payload
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|watchman_number| watchman_number.is_finite())
}

fn watchman_slot_set(
    watchman_setting: &mut WatchmanSetting,
    watchman_slot: &str,
    watchman_value: Option<f64>,
) -> bool {
    let Some(watchman_rule) = watchman_slots_find(watchman_setting.watchman_setting_kind)
        .iter()
        .find(|watchman_rule| watchman_rule.watchman_slot_name == watchman_slot)
    else {
        return false;
    };
    let watchman_bounds = super::watchman_bounds_read(watchman_rule.watchman_slot_axis);
    let watchman_result = match watchman_value {
        Some(watchman_number) => watchman_value_clamp(
            watchman_number,
            watchman_bounds.watchman_bounds_minimum,
            watchman_bounds.watchman_bounds_maximum,
            watchman_bounds.watchman_bounds_default,
        ),
        None => watchman_bounds.watchman_bounds_default,
    };
    *watchman_slot_write(watchman_setting, watchman_rule.watchman_slot_field) = watchman_result;
    true
}

fn watchman_setting_select(
    watchman_setting: &mut WatchmanSetting,
    watchman_list: &str,
    watchman_option: &str,
) -> bool {
    if watchman_list == "mode" {
        let watchman_mode = match watchman_setting.watchman_setting_kind {
            0 if watchman_option.eq_ignore_ascii_case("black") || watchman_option == "0" => Some(0),
            0 if watchman_option.eq_ignore_ascii_case("color") || watchman_option == "1" => Some(1),
            6 if watchman_option.eq_ignore_ascii_case("all") || watchman_option == "0" => Some(0),
            6 if watchman_option.eq_ignore_ascii_case("interior") || watchman_option == "1" => {
                Some(1)
            }
            _ => None,
        };
        if let Some(watchman_value) = watchman_mode {
            watchman_setting.watchman_setting_mode = watchman_value;
            return true;
        }
        return false;
    }
    if watchman_list == "profile"
        && let Some(watchman_token) = watchman_tokens_read(watchman_setting)
            .iter()
            .copied()
            .find(|watchman_token| watchman_token.eq_ignore_ascii_case(watchman_option))
    {
        watchman_setting.watchman_setting_profile = String::from(watchman_token);
        return true;
    }
    false
}

fn watchman_color_check(
    watchman_setting: &WatchmanSetting,
    watchman_kind: i32,
    watchman_color: [f64; 3],
) -> bool {
    watchman_kind == 0
        && watchman_setting.watchman_setting_mode == 1
        && watchman_color
            .iter()
            .all(|watchman_value| watchman_value.is_finite())
}

fn watchman_value_clamp(
    watchman_value: f64,
    watchman_minimum: f64,
    watchman_maximum: f64,
    watchman_default: f64,
) -> f64 {
    if watchman_value.is_finite() {
        watchman_value.clamp(watchman_minimum, watchman_maximum)
    } else {
        watchman_default
    }
}
