use alloc::vec::Vec;

use cadroue_workbench::blueprint::contract::{
    BlueprintAudioEdit, BlueprintAudioSpec, BlueprintDraftEdit, BlueprintOutputEdit,
    BlueprintReading, BlueprintReason, BlueprintStreamMode, BlueprintVerdict, BlueprintVideoEdit,
    BlueprintVideoSpec,
};
use cadroue_workbench::roundsman::contract::{
    RoundsmanCaseDenial, RoundsmanCaseReading, RoundsmanCaseRow, RoundsmanCaseStream,
};

use crate::blueprint::contract::{
    BlueprintAudioSnapshot, BlueprintOptionSnapshot, BlueprintReadingSnapshot,
    BlueprintRowSnapshot, BlueprintTrialSnapshot, BlueprintVideoSnapshot,
};

pub(super) fn blueprint_open_write(
    blueprint_result: Result<([u8; 16], BlueprintReading), BlueprintReason>,
    blueprint_output: &mut [u8; 16],
) -> u8 {
    match blueprint_result {
        Ok((blueprint_key, _)) => {
            *blueprint_output = blueprint_key;
            1
        }
        Err(blueprint_reason) => {
            *blueprint_output = [0u8; 16];
            blueprint_reason_convert(blueprint_reason)
        }
    }
}

pub(super) const fn blueprint_code_convert(blueprint_verdict: &BlueprintVerdict) -> u8 {
    match blueprint_verdict {
        BlueprintVerdict::VerdictAcceptance(_) => 1,
        BlueprintVerdict::VerdictRejection(blueprint_reason) => {
            blueprint_reason_convert(*blueprint_reason)
        }
    }
}

pub(super) const fn blueprint_denial_convert(
    blueprint_result: Result<(), RoundsmanCaseDenial>,
) -> u8 {
    match blueprint_result {
        Ok(()) => 1,
        Err(RoundsmanCaseDenial::RoundsmanCaseAbsence) => 9,
        Err(RoundsmanCaseDenial::RoundsmanCaseRunning) => 18,
        Err(RoundsmanCaseDenial::RoundsmanCaseExhaustion) => 19,
        Err(RoundsmanCaseDenial::RoundsmanCaseWorker) => 20,
    }
}

pub(super) const fn blueprint_reason_convert(blueprint_reason: BlueprintReason) -> u8 {
    match blueprint_reason {
        BlueprintReason::BlueprintReasonEmptiness => 2,
        BlueprintReason::BlueprintReasonExtension => 3,
        BlueprintReason::BlueprintReasonLocation => 4,
        BlueprintReason::BlueprintReasonKey => 5,
        BlueprintReason::BlueprintReasonUnavailability => 6,
        BlueprintReason::BlueprintReasonTab => 7,
        BlueprintReason::BlueprintReasonCatalogue => 8,
        BlueprintReason::BlueprintReasonAbsence => 9,
        BlueprintReason::BlueprintReasonSelection => 10,
        BlueprintReason::BlueprintReasonFixity => 11,
        BlueprintReason::BlueprintReasonStaleness => 12,
        BlueprintReason::BlueprintReasonContainer => 13,
        BlueprintReason::BlueprintReasonSize => 14,
        BlueprintReason::BlueprintReasonFramerate => 15,
        BlueprintReason::BlueprintReasonSample => 16,
        BlueprintReason::BlueprintReasonStorage => 17,
    }
}

pub(super) const fn blueprint_stream_convert(blueprint_stream: u8) -> Option<RoundsmanCaseStream> {
    match blueprint_stream {
        0 => Some(RoundsmanCaseStream::RoundsmanCasePicture),
        1 => Some(RoundsmanCaseStream::RoundsmanCaseSound),
        _ => None,
    }
}

pub(super) fn blueprint_edit_build(
    blueprint_field: u8,
    blueprint_presence: bool,
    blueprint_value: &str,
    blueprint_flag: bool,
) -> Result<BlueprintDraftEdit<'_>, BlueprintReason> {
    match blueprint_field {
        0 => Ok(BlueprintDraftEdit::BlueprintEditOutput(
            BlueprintOutputEdit::BlueprintEditPattern(blueprint_value),
        )),
        1 => Ok(BlueprintDraftEdit::BlueprintEditOutput(
            BlueprintOutputEdit::BlueprintEditContainer(blueprint_value),
        )),
        2 => Ok(BlueprintDraftEdit::BlueprintEditOutput(
            BlueprintOutputEdit::BlueprintEditExtension(blueprint_value),
        )),
        3 => Ok(BlueprintDraftEdit::BlueprintEditOutput(
            BlueprintOutputEdit::BlueprintEditCollision(blueprint_value),
        )),
        4 => Ok(BlueprintDraftEdit::BlueprintEditOutput(
            BlueprintOutputEdit::BlueprintEditSuffix(blueprint_presence.then_some(blueprint_value)),
        )),
        5 => Ok(BlueprintDraftEdit::BlueprintEditOutput(
            BlueprintOutputEdit::BlueprintEditLocation(blueprint_value),
        )),
        6 => Ok(BlueprintDraftEdit::BlueprintEditOutput(
            BlueprintOutputEdit::BlueprintEditFolder(blueprint_value),
        )),
        8 => blueprint_mode_parse(blueprint_value)
            .map(BlueprintVideoEdit::BlueprintEditMode)
            .map(BlueprintDraftEdit::BlueprintEditPicture),
        9 => Ok(BlueprintDraftEdit::BlueprintEditPicture(
            BlueprintVideoEdit::BlueprintEditEncoder(blueprint_value),
        )),
        10 => Ok(BlueprintDraftEdit::BlueprintEditPicture(
            BlueprintVideoEdit::BlueprintEditRate(blueprint_value),
        )),
        11 => Ok(BlueprintDraftEdit::BlueprintEditPicture(
            BlueprintVideoEdit::BlueprintEditQuality(blueprint_value),
        )),
        12 => Ok(BlueprintDraftEdit::BlueprintEditPicture(
            BlueprintVideoEdit::BlueprintEditSpeed(blueprint_value),
        )),
        13 => blueprint_number_parse(blueprint_value, BlueprintReason::BlueprintReasonSize)
            .map(BlueprintVideoEdit::BlueprintEditWidth)
            .map(BlueprintDraftEdit::BlueprintEditPicture),
        14 => blueprint_number_parse(blueprint_value, BlueprintReason::BlueprintReasonSize)
            .map(BlueprintVideoEdit::BlueprintEditHeight)
            .map(BlueprintDraftEdit::BlueprintEditPicture),
        15 => Ok(BlueprintDraftEdit::BlueprintEditPicture(
            BlueprintVideoEdit::BlueprintEditFramerate(blueprint_value),
        )),
        16 => Ok(BlueprintDraftEdit::BlueprintEditPicture(
            BlueprintVideoEdit::BlueprintEditLayout(blueprint_value),
        )),
        17 => Ok(BlueprintDraftEdit::BlueprintEditSound(
            BlueprintAudioEdit::BlueprintEditInclusion(blueprint_flag),
        )),
        18 => blueprint_mode_parse(blueprint_value)
            .map(BlueprintAudioEdit::BlueprintEditMode)
            .map(BlueprintDraftEdit::BlueprintEditSound),
        19 => Ok(BlueprintDraftEdit::BlueprintEditSound(
            BlueprintAudioEdit::BlueprintEditEncoder(blueprint_value),
        )),
        20 => Ok(BlueprintDraftEdit::BlueprintEditSound(
            BlueprintAudioEdit::BlueprintEditRate(blueprint_value),
        )),
        21 => Ok(BlueprintDraftEdit::BlueprintEditSound(
            BlueprintAudioEdit::BlueprintEditQuality(blueprint_value),
        )),
        22 => Ok(BlueprintDraftEdit::BlueprintEditSound(
            BlueprintAudioEdit::BlueprintEditSpeed(blueprint_value),
        )),
        23 => blueprint_number_parse(blueprint_value, BlueprintReason::BlueprintReasonSample)
            .map(BlueprintAudioEdit::BlueprintEditSample)
            .map(BlueprintDraftEdit::BlueprintEditSound),
        24 => Ok(BlueprintDraftEdit::BlueprintEditSound(
            BlueprintAudioEdit::BlueprintEditChannel(blueprint_value),
        )),
        25 => Ok(BlueprintDraftEdit::BlueprintEditPicture(
            BlueprintVideoEdit::BlueprintEditReactivity(blueprint_flag),
        )),
        _ => Err(BlueprintReason::BlueprintReasonUnavailability),
    }
}

pub(super) fn blueprint_option_build(
    blueprint_reading: &BlueprintReading,
) -> Vec<BlueprintOptionSnapshot> {
    blueprint_reading
        .blueprint_container_list
        .iter()
        .chain(&blueprint_reading.blueprint_extension_list)
        .chain(&blueprint_reading.blueprint_video_list)
        .chain(&blueprint_reading.blueprint_audio_list)
        .map(|blueprint_option| BlueprintOptionSnapshot {
            blueprint_option_bytes: blueprint_option.as_ptr(),
            blueprint_option_length: blueprint_option.len(),
        })
        .collect()
}

pub(super) fn blueprint_reading_build(
    blueprint_reading: &BlueprintReading,
    blueprint_option: &[BlueprintOptionSnapshot],
) -> BlueprintReadingSnapshot {
    let blueprint_content = &blueprint_reading.blueprint_reading_content;
    let blueprint_suffix = blueprint_content
        .blueprint_content_suffix
        .as_deref()
        .unwrap_or("");
    BlueprintReadingSnapshot {
        blueprint_option_pointer: blueprint_option.as_ptr(),
        blueprint_container_count: blueprint_reading.blueprint_container_list.len(),
        blueprint_extension_count: blueprint_reading.blueprint_extension_list.len(),
        blueprint_video_count: blueprint_reading.blueprint_video_list.len(),
        blueprint_audio_count: blueprint_reading.blueprint_audio_list.len(),
        blueprint_format_issue: u8::from(blueprint_reading.blueprint_format_issue),
        blueprint_revision: blueprint_reading.blueprint_reading_revision,
        blueprint_container_bytes: blueprint_content.blueprint_content_container.as_ptr(),
        blueprint_container_length: blueprint_content.blueprint_content_container.len(),
        blueprint_extension_bytes: blueprint_content.blueprint_content_extension.as_ptr(),
        blueprint_extension_length: blueprint_content.blueprint_content_extension.len(),
        blueprint_pattern_bytes: blueprint_content.blueprint_content_pattern.as_ptr(),
        blueprint_pattern_length: blueprint_content.blueprint_content_pattern.len(),
        blueprint_collision_bytes: blueprint_content.blueprint_content_collision.as_ptr(),
        blueprint_collision_length: blueprint_content.blueprint_content_collision.len(),
        blueprint_suffix_bytes: blueprint_suffix.as_ptr(),
        blueprint_suffix_length: blueprint_suffix.len(),
        blueprint_location_bytes: blueprint_content.blueprint_content_location.as_ptr(),
        blueprint_location_length: blueprint_content.blueprint_content_location.len(),
        blueprint_folder_bytes: blueprint_content.blueprint_content_folder.as_ptr(),
        blueprint_folder_length: blueprint_content.blueprint_content_folder.len(),
        blueprint_video: blueprint_video_build(&blueprint_content.blueprint_content_video),
        blueprint_audio: blueprint_audio_build(&blueprint_content.blueprint_content_audio),
    }
}

pub(super) fn blueprint_rows_build(
    blueprint_rows: &[RoundsmanCaseRow],
) -> Vec<BlueprintRowSnapshot> {
    blueprint_rows
        .iter()
        .map(|blueprint_row| BlueprintRowSnapshot {
            blueprint_success: u8::from(blueprint_row.roundsman_row_success),
            blueprint_family_bytes: blueprint_row.roundsman_row_family.as_ptr(),
            blueprint_family_length: blueprint_row.roundsman_row_family.len(),
            blueprint_encoder_bytes: blueprint_row.roundsman_row_encoder.as_ptr(),
            blueprint_encoder_length: blueprint_row.roundsman_row_encoder.len(),
            blueprint_detail_bytes: blueprint_row.roundsman_row_detail.as_ptr(),
            blueprint_detail_length: blueprint_row.roundsman_row_detail.len(),
        })
        .collect()
}

pub(super) fn blueprint_trial_build(
    blueprint_reading: &RoundsmanCaseReading,
    blueprint_rows: &[BlueprintRowSnapshot],
) -> BlueprintTrialSnapshot {
    BlueprintTrialSnapshot {
        blueprint_running: u8::from(blueprint_reading.roundsman_case_running),
        blueprint_failure: u8::from(blueprint_reading.roundsman_case_failure),
        blueprint_cancellation: u8::from(blueprint_reading.roundsman_case_cancellation),
        blueprint_revision_presence: u8::from(blueprint_reading.roundsman_case_revision.is_some()),
        blueprint_revision: blueprint_reading.roundsman_case_revision.unwrap_or(0),
        blueprint_rows: blueprint_rows.as_ptr(),
        blueprint_rows_length: blueprint_rows.len(),
    }
}

const fn blueprint_mode_convert(blueprint_mode: BlueprintStreamMode) -> u8 {
    match blueprint_mode {
        BlueprintStreamMode::BlueprintModeCopying => 0,
        BlueprintStreamMode::BlueprintModeConversion => 1,
        BlueprintStreamMode::BlueprintModeExclusion => 2,
    }
}

fn blueprint_video_build(blueprint_video: &BlueprintVideoSpec) -> BlueprintVideoSnapshot {
    BlueprintVideoSnapshot {
        blueprint_mode: blueprint_mode_convert(blueprint_video.blueprint_video_mode),
        blueprint_reactivity: u8::from(blueprint_video.blueprint_video_reactivity),
        blueprint_width_presence: u8::from(blueprint_video.blueprint_video_width.is_some()),
        blueprint_height_presence: u8::from(blueprint_video.blueprint_video_height.is_some()),
        blueprint_width: blueprint_video.blueprint_video_width.unwrap_or(0),
        blueprint_height: blueprint_video.blueprint_video_height.unwrap_or(0),
        blueprint_encoder_bytes: blueprint_video.blueprint_video_encoder.as_ptr(),
        blueprint_encoder_length: blueprint_video.blueprint_video_encoder.len(),
        blueprint_rate_bytes: blueprint_video.blueprint_video_rate.as_ptr(),
        blueprint_rate_length: blueprint_video.blueprint_video_rate.len(),
        blueprint_quality_bytes: blueprint_video.blueprint_video_quality.as_ptr(),
        blueprint_quality_length: blueprint_video.blueprint_video_quality.len(),
        blueprint_speed_bytes: blueprint_video.blueprint_video_speed.as_ptr(),
        blueprint_speed_length: blueprint_video.blueprint_video_speed.len(),
        blueprint_framerate_bytes: blueprint_video.blueprint_video_framerate.as_ptr(),
        blueprint_framerate_length: blueprint_video.blueprint_video_framerate.len(),
        blueprint_layout_bytes: blueprint_video.blueprint_video_layout.as_ptr(),
        blueprint_layout_length: blueprint_video.blueprint_video_layout.len(),
    }
}

fn blueprint_audio_build(blueprint_audio: &BlueprintAudioSpec) -> BlueprintAudioSnapshot {
    BlueprintAudioSnapshot {
        blueprint_inclusion: u8::from(blueprint_audio.blueprint_audio_inclusion),
        blueprint_mode: blueprint_mode_convert(blueprint_audio.blueprint_audio_mode),
        blueprint_sample_presence: u8::from(blueprint_audio.blueprint_audio_sample.is_some()),
        blueprint_sample: blueprint_audio.blueprint_audio_sample.unwrap_or(0),
        blueprint_encoder_bytes: blueprint_audio.blueprint_audio_encoder.as_ptr(),
        blueprint_encoder_length: blueprint_audio.blueprint_audio_encoder.len(),
        blueprint_rate_bytes: blueprint_audio.blueprint_audio_rate.as_ptr(),
        blueprint_rate_length: blueprint_audio.blueprint_audio_rate.len(),
        blueprint_quality_bytes: blueprint_audio.blueprint_audio_quality.as_ptr(),
        blueprint_quality_length: blueprint_audio.blueprint_audio_quality.len(),
        blueprint_speed_bytes: blueprint_audio.blueprint_audio_speed.as_ptr(),
        blueprint_speed_length: blueprint_audio.blueprint_audio_speed.len(),
        blueprint_channel_bytes: blueprint_audio.blueprint_audio_channel.as_ptr(),
        blueprint_channel_length: blueprint_audio.blueprint_audio_channel.len(),
    }
}

fn blueprint_mode_parse(blueprint_value: &str) -> Result<BlueprintStreamMode, BlueprintReason> {
    let blueprint_word = blueprint_value.trim();
    if blueprint_word.eq_ignore_ascii_case("copy") {
        Ok(BlueprintStreamMode::BlueprintModeCopying)
    } else if blueprint_word.eq_ignore_ascii_case("encode") {
        Ok(BlueprintStreamMode::BlueprintModeConversion)
    } else if blueprint_word.eq_ignore_ascii_case("exclude") {
        Ok(BlueprintStreamMode::BlueprintModeExclusion)
    } else {
        Err(BlueprintReason::BlueprintReasonEmptiness)
    }
}

fn blueprint_number_parse(
    blueprint_value: &str,
    blueprint_reason: BlueprintReason,
) -> Result<Option<u32>, BlueprintReason> {
    let blueprint_word = blueprint_value.trim();
    if blueprint_word.is_empty() || blueprint_word.eq_ignore_ascii_case("source") {
        return Ok(None);
    }
    let blueprint_number = blueprint_word
        .parse::<u32>()
        .map_err(|_| blueprint_reason)?;
    if blueprint_number == 0 {
        return Err(blueprint_reason);
    }
    Ok(Some(blueprint_number))
}
