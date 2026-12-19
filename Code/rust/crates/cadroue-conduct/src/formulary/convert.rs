use alloc::vec::Vec;

use cadroue_workbench::formulary::contract::{
    FormularyAbility, FormularyOrigin, FormularyReading, FormularyReason, FormularyRefusal,
    FormularyVerdict,
};

use crate::formulary::contract::{
    FormularyGroupSnapshot, FormularyPresetSnapshot, FormularySnapshot, FormularyViewSink,
};

const fn formulary_reason_convert(formulary_reason: FormularyReason) -> u8 {
    match formulary_reason {
        FormularyReason::FormularyReasonAbsence => 2,
        FormularyReason::FormularyReasonFixity => 3,
        FormularyReason::FormularyReasonSelection => 4,
        FormularyReason::FormularyReasonEmptiness => 5,
        FormularyReason::FormularyReasonStasis => 6,
        FormularyReason::FormularyReasonCollision => 7,
        FormularyReason::FormularyReasonOrigin => 8,
        FormularyReason::FormularyReasonOrder => 11,
    }
}

fn formulary_refusal_convert(formulary_refusal: &FormularyRefusal) -> (u8, &str) {
    match formulary_refusal {
        FormularyRefusal::FormularyRefusalPort(formulary_detail) => (12, formulary_detail),
        FormularyRefusal::FormularyRefusalMalformation => (13, ""),
        FormularyRefusal::FormularyRefusalBlockage => (14, ""),
        FormularyRefusal::FormularyRefusalName => (15, ""),
        FormularyRefusal::FormularyRefusalEmptiness => (16, ""),
        FormularyRefusal::FormularyRefusalCollision => (17, ""),
        FormularyRefusal::FormularyRefusalAbsence => (18, ""),
    }
}

const fn formulary_origin_convert(formulary_origin: FormularyOrigin) -> u8 {
    match formulary_origin {
        FormularyOrigin::FormularyNativeOrigin => 0,
        FormularyOrigin::FormularyOriginUser => 1,
    }
}

const fn formulary_ability_convert(formulary_ability: FormularyAbility) -> u8 {
    match formulary_ability {
        FormularyAbility::FormularyAbilityDeletion => 0,
        FormularyAbility::FormularyAbilityNaming => 1,
        FormularyAbility::FormularyAbilityPlacement => 2,
        FormularyAbility::FormularyAbilityAcceptance => 3,
        FormularyAbility::FormularyAbilityReversion => 4,
    }
}

pub(super) fn formulary_reply_format(
    formulary_result: &Result<FormularyVerdict, FormularyRefusal>,
) -> (u8, Option<&str>) {
    match formulary_result {
        Ok(FormularyVerdict::FormularyAcceptance(_)) => (1, None),
        Ok(FormularyVerdict::FormularyRejection(formulary_reason)) => {
            (formulary_reason_convert(*formulary_reason), None)
        }
        Err(FormularyRefusal::FormularyRefusalPort(formulary_detail)) => {
            (12, Some(formulary_detail.as_str()))
        }
        Err(formulary_refusal) => (formulary_refusal_convert(formulary_refusal).0, None),
    }
}

const fn formulary_empty_build() -> FormularySnapshot {
    FormularySnapshot {
        formulary_verdict: 1,
        formulary_blockage: 0,
        formulary_identifier: 0,
        formulary_detail_bytes: "".as_ptr(),
        formulary_detail_length: 0,
        formulary_selection_bytes: "".as_ptr(),
        formulary_selection_length: 0,
        formulary_container_bytes: "".as_ptr(),
        formulary_container_length: 0,
        formulary_video_bytes: "".as_ptr(),
        formulary_video_length: 0,
        formulary_audio_bytes: "".as_ptr(),
        formulary_audio_length: 0,
        formulary_output_bytes: "".as_ptr(),
        formulary_output_length: 0,
        formulary_groups: [].as_ptr(),
        formulary_groups_length: 0,
    }
}

pub(super) unsafe fn formulary_view_send(
    formulary_result: &Result<FormularyReading, FormularyRefusal>,
    conduct_context: isize,
    formulary_sink: FormularyViewSink,
) {
    let Ok(formulary_reading) = formulary_result else {
        let Err(formulary_refusal) = formulary_result else {
            return;
        };
        let (formulary_verdict, formulary_detail) = formulary_refusal_convert(formulary_refusal);
        let formulary_snapshot = FormularySnapshot {
            formulary_verdict,
            formulary_detail_bytes: formulary_detail.as_ptr(),
            formulary_detail_length: formulary_detail.len(),
            ..formulary_empty_build()
        };
        unsafe { formulary_sink(conduct_context, &formulary_snapshot) };
        return;
    };
    let formulary_abilities: Vec<u8> = formulary_reading
        .formulary_reading_groups
        .iter()
        .flat_map(|formulary_group| formulary_group.formulary_group_presets.iter())
        .flat_map(|formulary_preset| formulary_preset.formulary_preset_abilities.iter().copied())
        .map(formulary_ability_convert)
        .collect();
    let mut formulary_ability_rest = formulary_abilities.as_slice();
    let formulary_presets: Vec<FormularyPresetSnapshot> = formulary_reading
        .formulary_reading_groups
        .iter()
        .flat_map(|formulary_group| formulary_group.formulary_group_presets.iter())
        .map(|formulary_preset| {
            let formulary_count = formulary_preset.formulary_preset_abilities.len();
            let formulary_slice;
            (formulary_slice, formulary_ability_rest) = formulary_ability_rest
                .split_at_checked(formulary_count)
                .unwrap_or((&[], &[]));
            FormularyPresetSnapshot {
                formulary_identifier: formulary_preset.formulary_preset_identifier,
                formulary_name_bytes: formulary_preset.formulary_preset_name.as_ptr(),
                formulary_name_length: formulary_preset.formulary_preset_name.len(),
                formulary_label_bytes: formulary_preset.formulary_preset_label.as_ptr(),
                formulary_label_length: formulary_preset.formulary_preset_label.len(),
                formulary_origin: formulary_origin_convert(
                    formulary_preset.formulary_preset_origin,
                ),
                formulary_modification: u8::from(formulary_preset.formulary_preset_modification),
                formulary_support: u8::from(formulary_preset.formulary_preset_support),
                formulary_hindrance_presence: u8::from(formulary_preset.formulary_preset_hindrance),
                formulary_abilities: formulary_slice.as_ptr(),
                formulary_abilities_length: formulary_slice.len(),
            }
        })
        .collect();
    let mut formulary_preset_rest = formulary_presets.as_slice();
    let formulary_groups: Vec<FormularyGroupSnapshot> = formulary_reading
        .formulary_reading_groups
        .iter()
        .map(|formulary_group| {
            let formulary_count = formulary_group.formulary_group_presets.len();
            let formulary_slice;
            (formulary_slice, formulary_preset_rest) = formulary_preset_rest
                .split_at_checked(formulary_count)
                .unwrap_or((&[], &[]));
            let formulary_name = formulary_group
                .formulary_group_name
                .as_deref()
                .unwrap_or("");
            FormularyGroupSnapshot {
                formulary_name_presence: u8::from(formulary_group.formulary_group_name.is_some()),
                formulary_origin: formulary_origin_convert(formulary_group.formulary_group_origin),
                formulary_name_bytes: formulary_name.as_ptr(),
                formulary_name_length: formulary_name.len(),
                formulary_presets: formulary_slice.as_ptr(),
                formulary_presets_length: formulary_slice.len(),
            }
        })
        .collect();
    let formulary_summary = &formulary_reading.formulary_reading_summary;
    let formulary_snapshot = FormularySnapshot {
        formulary_blockage: u8::from(formulary_reading.formulary_reading_blockage),
        formulary_identifier: formulary_reading.formulary_reading_identifier,
        formulary_selection_bytes: formulary_reading.formulary_reading_selection.as_ptr(),
        formulary_selection_length: formulary_reading.formulary_reading_selection.len(),
        formulary_container_bytes: formulary_summary.formulary_summary_container.as_ptr(),
        formulary_container_length: formulary_summary.formulary_summary_container.len(),
        formulary_video_bytes: formulary_summary.formulary_summary_video.as_ptr(),
        formulary_video_length: formulary_summary.formulary_summary_video.len(),
        formulary_audio_bytes: formulary_summary.formulary_summary_audio.as_ptr(),
        formulary_audio_length: formulary_summary.formulary_summary_audio.len(),
        formulary_output_bytes: formulary_summary.formulary_summary_output.as_ptr(),
        formulary_output_length: formulary_summary.formulary_summary_output.len(),
        formulary_groups: formulary_groups.as_ptr(),
        formulary_groups_length: formulary_groups.len(),
        ..formulary_empty_build()
    };
    unsafe { formulary_sink(conduct_context, &formulary_snapshot) };
}
