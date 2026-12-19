use alloc::string::String;

use crate::blueprint::contract::{
    BlueprintAudioEdit, BlueprintAudioSpec, BlueprintContent, BlueprintDraftEdit,
    BlueprintOutputEdit, BlueprintReading, BlueprintReason, BlueprintVideoEdit, BlueprintVideoSpec,
};
use crate::blueprint::draft::{self, BlueprintDraft};
use crate::blueprint::registry::BlueprintRegistry;

pub(super) fn blueprint_edit_run(
    blueprint_registry: &mut BlueprintRegistry,
    blueprint_key: [u8; 16],
    blueprint_edit: &BlueprintDraftEdit<'_>,
) -> Result<BlueprintReading, BlueprintReason> {
    let blueprint_draft = blueprint_registry
        .blueprint_editor_write(blueprint_key)
        .ok_or(BlueprintReason::BlueprintReasonUnavailability)?;
    blueprint_edit_apply(blueprint_draft, blueprint_edit)?;
    let blueprint_reading = draft::blueprint_reading_build(blueprint_draft);
    Ok(blueprint_reading)
}

fn blueprint_edit_apply(
    blueprint_draft: &mut BlueprintDraft,
    blueprint_edit: &BlueprintDraftEdit<'_>,
) -> Result<(), BlueprintReason> {
    let blueprint_revision = draft::blueprint_revision_prepare(blueprint_draft)?;
    match blueprint_edit {
        BlueprintDraftEdit::BlueprintEditOutput(blueprint_output) => {
            blueprint_output_apply(
                &mut blueprint_draft.blueprint_draft_current,
                *blueprint_output,
            )?;
            let formulary_content = &blueprint_draft
                .blueprint_draft_selection
                .formulary_entry_content;
            let blueprint_content = &mut blueprint_draft.blueprint_draft_current;
            match blueprint_output {
                BlueprintOutputEdit::BlueprintEditLocation(_) => {
                    blueprint_content.blueprint_content_folder = draft::blueprint_folder_read(
                        formulary_content,
                        &blueprint_content.blueprint_content_location,
                    );
                }
                BlueprintOutputEdit::BlueprintEditCollision(_) => {
                    blueprint_content.blueprint_content_suffix = draft::blueprint_suffix_read(
                        formulary_content,
                        &blueprint_content.blueprint_content_collision,
                    );
                }
                _ => {}
            }
        }
        BlueprintDraftEdit::BlueprintEditPicture(blueprint_video) => {
            blueprint_video_apply(
                &mut blueprint_draft
                    .blueprint_draft_current
                    .blueprint_content_video,
                *blueprint_video,
            )?;
        }
        BlueprintDraftEdit::BlueprintEditSound(blueprint_audio) => {
            blueprint_audio_apply(
                &mut blueprint_draft
                    .blueprint_draft_current
                    .blueprint_content_audio,
                *blueprint_audio,
            )?;
        }
    }
    blueprint_draft.blueprint_draft_revision = blueprint_revision;
    Ok(())
}

fn blueprint_string_set(
    blueprint_target: &mut String,
    blueprint_value: &str,
    blueprint_reason: BlueprintReason,
) -> Result<(), BlueprintReason> {
    let blueprint_word = blueprint_value.trim();
    if blueprint_word.is_empty() {
        return Err(blueprint_reason);
    }
    *blueprint_target = String::from(blueprint_word);
    Ok(())
}

fn blueprint_number_set(
    blueprint_target: &mut Option<u32>,
    blueprint_value: Option<u32>,
    blueprint_reason: BlueprintReason,
) -> Result<(), BlueprintReason> {
    if blueprint_value == Some(0) {
        return Err(blueprint_reason);
    }
    *blueprint_target = blueprint_value;
    Ok(())
}

fn blueprint_output_apply(
    blueprint_content: &mut BlueprintContent,
    blueprint_edit: BlueprintOutputEdit<'_>,
) -> Result<(), BlueprintReason> {
    match blueprint_edit {
        BlueprintOutputEdit::BlueprintEditPattern(blueprint_value) => {
            blueprint_pattern_check(blueprint_value)?;
            blueprint_string_set(
                &mut blueprint_content.blueprint_content_pattern,
                blueprint_value,
                BlueprintReason::BlueprintReasonEmptiness,
            )?;
        }
        BlueprintOutputEdit::BlueprintEditToken(
            blueprint_offset,
            blueprint_token,
            blueprint_count,
        ) => {
            blueprint_content.blueprint_content_pattern = blueprint_pattern_insert(
                &blueprint_content.blueprint_content_pattern,
                blueprint_offset,
                blueprint_token,
                blueprint_count,
            )?;
        }
        BlueprintOutputEdit::BlueprintEditContainer(blueprint_value) => blueprint_string_set(
            &mut blueprint_content.blueprint_content_container,
            blueprint_value,
            BlueprintReason::BlueprintReasonContainer,
        )?,
        BlueprintOutputEdit::BlueprintEditExtension(blueprint_value) => {
            blueprint_content.blueprint_content_extension = String::from(blueprint_value.trim());
        }
        BlueprintOutputEdit::BlueprintEditCollision(blueprint_value) => blueprint_string_set(
            &mut blueprint_content.blueprint_content_collision,
            blueprint_value,
            BlueprintReason::BlueprintReasonEmptiness,
        )?,
        BlueprintOutputEdit::BlueprintEditSuffix(blueprint_value) => {
            blueprint_content.blueprint_content_suffix = blueprint_value
                .map(str::trim)
                .filter(|blueprint_word| !blueprint_word.is_empty())
                .map(String::from);
        }
        BlueprintOutputEdit::BlueprintEditLocation(blueprint_value) => blueprint_string_set(
            &mut blueprint_content.blueprint_content_location,
            blueprint_value,
            BlueprintReason::BlueprintReasonLocation,
        )?,
        BlueprintOutputEdit::BlueprintEditFolder(blueprint_value) => {
            blueprint_content.blueprint_content_folder = String::from(blueprint_value.trim());
        }
    }
    Ok(())
}

fn blueprint_video_apply(
    blueprint_video: &mut BlueprintVideoSpec,
    blueprint_edit: BlueprintVideoEdit<'_>,
) -> Result<(), BlueprintReason> {
    match blueprint_edit {
        BlueprintVideoEdit::BlueprintEditMode(blueprint_mode) => {
            blueprint_video.blueprint_video_mode = blueprint_mode;
        }
        BlueprintVideoEdit::BlueprintEditEncoder(blueprint_value) => {
            blueprint_video.blueprint_video_encoder = String::from(blueprint_value.trim());
        }
        BlueprintVideoEdit::BlueprintEditRate(blueprint_value) => {
            blueprint_video.blueprint_video_rate = String::from(blueprint_value.trim());
        }
        BlueprintVideoEdit::BlueprintEditQuality(blueprint_value) => {
            blueprint_video.blueprint_video_quality = String::from(blueprint_value.trim());
        }
        BlueprintVideoEdit::BlueprintEditSpeed(blueprint_value) => {
            blueprint_video.blueprint_video_speed = String::from(blueprint_value.trim());
        }
        BlueprintVideoEdit::BlueprintEditReactivity(blueprint_reactivity) => {
            blueprint_video.blueprint_video_reactivity = blueprint_reactivity;
        }
        BlueprintVideoEdit::BlueprintEditWidth(blueprint_width) => blueprint_number_set(
            &mut blueprint_video.blueprint_video_width,
            blueprint_width,
            BlueprintReason::BlueprintReasonSize,
        )?,
        BlueprintVideoEdit::BlueprintEditHeight(blueprint_height) => blueprint_number_set(
            &mut blueprint_video.blueprint_video_height,
            blueprint_height,
            BlueprintReason::BlueprintReasonSize,
        )?,
        BlueprintVideoEdit::BlueprintEditFramerate(blueprint_value) => {
            blueprint_video.blueprint_video_framerate =
                String::from(blueprint_framerate_check(blueprint_value)?);
        }
        BlueprintVideoEdit::BlueprintEditLayout(blueprint_value) => {
            blueprint_video.blueprint_video_layout = String::from(blueprint_value.trim());
        }
    }
    Ok(())
}

fn blueprint_audio_apply(
    blueprint_audio: &mut BlueprintAudioSpec,
    blueprint_edit: BlueprintAudioEdit<'_>,
) -> Result<(), BlueprintReason> {
    match blueprint_edit {
        BlueprintAudioEdit::BlueprintEditInclusion(blueprint_inclusion) => {
            blueprint_audio.blueprint_audio_inclusion = blueprint_inclusion;
        }
        BlueprintAudioEdit::BlueprintEditMode(blueprint_mode) => {
            blueprint_audio.blueprint_audio_mode = blueprint_mode;
        }
        BlueprintAudioEdit::BlueprintEditEncoder(blueprint_value) => {
            blueprint_audio.blueprint_audio_encoder = String::from(blueprint_value.trim());
        }
        BlueprintAudioEdit::BlueprintEditRate(blueprint_value) => {
            blueprint_audio.blueprint_audio_rate = String::from(blueprint_value.trim());
        }
        BlueprintAudioEdit::BlueprintEditQuality(blueprint_value) => {
            blueprint_audio.blueprint_audio_quality = String::from(blueprint_value.trim());
        }
        BlueprintAudioEdit::BlueprintEditSpeed(blueprint_value) => {
            blueprint_audio.blueprint_audio_speed = String::from(blueprint_value.trim());
        }
        BlueprintAudioEdit::BlueprintEditSample(blueprint_sample) => blueprint_number_set(
            &mut blueprint_audio.blueprint_audio_sample,
            blueprint_sample,
            BlueprintReason::BlueprintReasonSample,
        )?,
        BlueprintAudioEdit::BlueprintEditChannel(blueprint_value) => {
            let blueprint_word = blueprint_value.trim();
            blueprint_audio.blueprint_audio_channel =
                if blueprint_word.eq_ignore_ascii_case("source") {
                    String::new()
                } else {
                    String::from(blueprint_word)
                };
        }
    }
    Ok(())
}

fn blueprint_framerate_check(blueprint_value: &str) -> Result<&str, BlueprintReason> {
    let blueprint_word = blueprint_value.trim();
    if blueprint_word.is_empty() || blueprint_word.eq_ignore_ascii_case("source") {
        return Ok("");
    }
    if blueprint_rational_check(blueprint_word) || blueprint_decimal_check(blueprint_word) {
        return Ok(blueprint_word);
    }
    Err(BlueprintReason::BlueprintReasonFramerate)
}

fn blueprint_rational_check(blueprint_word: &str) -> bool {
    let Some((blueprint_numerator, blueprint_denominator)) = blueprint_word.split_once('/') else {
        return false;
    };
    let Ok(blueprint_numerator) = blueprint_numerator.trim().parse::<u64>() else {
        return false;
    };
    let Ok(blueprint_denominator) = blueprint_denominator.trim().parse::<u64>() else {
        return false;
    };
    blueprint_numerator > 0 && blueprint_denominator > 0
}

fn blueprint_decimal_check(blueprint_word: &str) -> bool {
    let Ok(blueprint_framerate) = blueprint_word.parse::<f64>() else {
        return false;
    };
    blueprint_framerate.is_finite() && blueprint_framerate > 0.0
}

fn blueprint_pattern_insert(
    blueprint_pattern: &str,
    blueprint_offset: u32,
    blueprint_token: &str,
    blueprint_count: Option<u32>,
) -> Result<String, BlueprintReason> {
    let blueprint_marker = super::blueprint_token_format(blueprint_token, blueprint_count)
        .ok_or(BlueprintReason::BlueprintReasonEmptiness)?;
    let blueprint_byte_index = blueprint_offset_find(blueprint_pattern, blueprint_offset)?;
    let (blueprint_prefix, blueprint_suffix) = blueprint_pattern.split_at(blueprint_byte_index);
    let mut blueprint_new_pattern =
        String::with_capacity(blueprint_pattern.len() + blueprint_marker.len());
    blueprint_new_pattern.push_str(blueprint_prefix);
    blueprint_new_pattern.push_str(&blueprint_marker);
    blueprint_new_pattern.push_str(blueprint_suffix);
    Ok(blueprint_new_pattern)
}

fn blueprint_pattern_check(mut blueprint_pattern: &str) -> Result<(), BlueprintReason> {
    while !blueprint_pattern.is_empty() {
        let (blueprint_span, _, _) = super::blueprint_span_read(blueprint_pattern)
            .ok_or(BlueprintReason::BlueprintReasonEmptiness)?;
        blueprint_pattern = blueprint_pattern.split_at(blueprint_span.len()).1;
    }
    Ok(())
}

fn blueprint_offset_find(
    mut blueprint_pattern: &str,
    blueprint_offset: u32,
) -> Result<usize, BlueprintReason> {
    let blueprint_target = blueprint_offset as usize;
    let mut blueprint_units = 0;
    let mut blueprint_position = 0;
    let mut blueprint_index = None;
    while !blueprint_pattern.is_empty() {
        let (blueprint_span, blueprint_word, _) = super::blueprint_span_read(blueprint_pattern)
            .ok_or(BlueprintReason::BlueprintReasonEmptiness)?;
        if blueprint_units == blueprint_target {
            blueprint_index = Some(blueprint_position);
        }
        if blueprint_word.is_empty() {
            for blueprint_char in blueprint_span.chars() {
                if blueprint_units == blueprint_target {
                    blueprint_index = Some(blueprint_position);
                }
                blueprint_units += blueprint_char.len_utf16();
                blueprint_position += blueprint_char.len_utf8();
            }
        } else {
            blueprint_units += blueprint_span.encode_utf16().count();
            blueprint_position += blueprint_span.len();
        }
        blueprint_pattern = blueprint_pattern.split_at(blueprint_span.len()).1;
    }
    if blueprint_units == blueprint_target {
        return Ok(blueprint_position);
    }
    blueprint_index.ok_or(BlueprintReason::BlueprintReasonSize)
}
