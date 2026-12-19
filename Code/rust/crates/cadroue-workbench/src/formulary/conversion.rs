use alloc::vec::Vec;

use cadroue_application::formulary::contract as formulary_unit;

use crate::formulary::contract::{
    FormularyAudio, FormularyContent, FormularyEncoding, FormularyEntry, FormularyFolder,
    FormularyOrigin, FormularyRefusal, FormularyRule, FormularyStream, FormularyVideo,
};

use super::session::{self, FormularyState};

pub(super) fn formulary_entry_convert(
    formulary_unit_entry: formulary_unit::FormularyEntry,
) -> FormularyEntry {
    let formulary_entry_name = formulary_unit_entry.formulary_entry_name;
    FormularyEntry {
        formulary_entry_identifier: 0,
        formulary_entry_label: formulary_entry_name.clone(),
        formulary_entry_name,
        formulary_entry_group: formulary_unit_entry.formulary_entry_group,
        formulary_entry_origin: FormularyOrigin::FormularyOriginUser,
        formulary_entry_content: FormularyContent {
            formulary_entry_encoding: formulary_encoding_convert(
                formulary_unit_entry.formulary_entry_encoding,
            ),
            formulary_entry_folder: formulary_folder_convert(
                formulary_unit_entry.formulary_entry_folder,
            ),
            formulary_output_suffix: formulary_unit_entry.formulary_output_suffix,
            formulary_source_suffix: formulary_unit_entry.formulary_source_suffix,
        },
    }
}

fn formulary_rule_convert(formulary_unit_rule: formulary_unit::FormularyRule) -> FormularyRule {
    FormularyRule {
        formulary_rule_inclusion: formulary_unit_rule.formulary_rule_inclusion,
        formulary_rule_entirety: formulary_unit_rule.formulary_rule_entirety,
        formulary_rule_exclusion: formulary_unit_rule.formulary_rule_exclusion,
    }
}

pub(super) fn formulary_streams_read(
    formulary_entry: &FormularyEntry,
) -> (&FormularyStream, &FormularyStream) {
    let formulary_encoding = &formulary_entry
        .formulary_entry_content
        .formulary_entry_encoding;
    (
        &formulary_encoding
            .formulary_encoding_video
            .formulary_video_stream,
        &formulary_encoding
            .formulary_encoding_audio
            .formulary_audio_stream,
    )
}

pub(super) fn formulary_rules_convert(
    formulary_unit_video: formulary_unit::FormularyRule,
    formulary_unit_audio: formulary_unit::FormularyRule,
) -> (FormularyRule, FormularyRule) {
    (
        formulary_rule_convert(formulary_unit_video),
        formulary_rule_convert(formulary_unit_audio),
    )
}

pub(super) fn formulary_entries_convert(
    formulary_unit_entries: Vec<formulary_unit::FormularyEntry>,
) -> Vec<FormularyEntry> {
    formulary_unit_entries
        .into_iter()
        .map(formulary_entry_convert)
        .collect()
}

pub(super) fn formulary_record_convert(
    formulary_entry: &FormularyEntry,
) -> formulary_unit::FormularyEntry {
    let formulary_content = &formulary_entry.formulary_entry_content;
    formulary_unit::FormularyEntry {
        formulary_entry_name: formulary_entry.formulary_entry_name.clone(),
        formulary_entry_group: formulary_entry.formulary_entry_group.clone(),
        formulary_entry_encoding: formulary_encoding_build(
            &formulary_content.formulary_entry_encoding,
        ),
        formulary_entry_folder: formulary_folder_build(&formulary_content.formulary_entry_folder),
        formulary_output_suffix: formulary_content.formulary_output_suffix.clone(),
        formulary_source_suffix: formulary_content.formulary_source_suffix.clone(),
    }
}

pub(super) fn formulary_records_convert(
    formulary_entries: &[FormularyEntry],
) -> Vec<formulary_unit::FormularyEntry> {
    formulary_entries
        .iter()
        .map(formulary_record_convert)
        .collect()
}

pub(super) fn formulary_entries_sync(
    formulary_state: &mut FormularyState,
    formulary_local_entries: &[FormularyEntry],
    formulary_saved_entries: Vec<formulary_unit::FormularyEntry>,
) -> Result<Vec<FormularyEntry>, FormularyRefusal> {
    let mut formulary_entries = Vec::with_capacity(formulary_saved_entries.len());
    for formulary_unit_entry in formulary_saved_entries {
        let formulary_key = formulary_unit_entry
            .formulary_entry_name
            .trim()
            .to_lowercase();
        let formulary_existing_entry = formulary_local_entries.iter().find(|formulary_entry| {
            formulary_entry.formulary_entry_name.trim().to_lowercase() == formulary_key
        });
        let mut formulary_entry = formulary_entry_convert(formulary_unit_entry);
        formulary_entry.formulary_entry_origin = FormularyOrigin::FormularyOriginUser;
        if let Some(formulary_existing_entry) = formulary_existing_entry {
            formulary_entry.formulary_entry_identifier =
                formulary_existing_entry.formulary_entry_identifier;
        } else {
            formulary_entry.formulary_entry_identifier =
                session::formulary_serial_create(formulary_state)?;
        }
        formulary_entries.push(formulary_entry);
    }
    Ok(formulary_entries)
}

pub(super) fn formulary_refusal_convert(
    formulary_refusal: formulary_unit::FormularyRefusal,
) -> FormularyRefusal {
    match formulary_refusal {
        formulary_unit::FormularyRefusal::FormularyRefusalPort(formulary_message) => {
            FormularyRefusal::FormularyRefusalPort(formulary_message)
        }
        formulary_unit::FormularyRefusal::FormularyRefusalMalformation => {
            FormularyRefusal::FormularyRefusalMalformation
        }
        formulary_unit::FormularyRefusal::FormularyRefusalBlockage => {
            FormularyRefusal::FormularyRefusalBlockage
        }
        formulary_unit::FormularyRefusal::FormularyRefusalName => {
            FormularyRefusal::FormularyRefusalName
        }
        formulary_unit::FormularyRefusal::FormularyRefusalEmptiness => {
            FormularyRefusal::FormularyRefusalEmptiness
        }
        formulary_unit::FormularyRefusal::FormularyRefusalCollision => {
            FormularyRefusal::FormularyRefusalCollision
        }
        formulary_unit::FormularyRefusal::FormularyRefusalAbsence => {
            FormularyRefusal::FormularyRefusalAbsence
        }
    }
}

fn formulary_folder_convert(formulary_folder: formulary_unit::FormularyFolder) -> FormularyFolder {
    FormularyFolder {
        formulary_folder_subfolder: formulary_folder.formulary_folder_subfolder,
        formulary_folder_sibling: formulary_folder.formulary_folder_sibling,
        formulary_folder_custom: formulary_folder.formulary_folder_custom,
    }
}

fn formulary_folder_build(formulary_folder: &FormularyFolder) -> formulary_unit::FormularyFolder {
    formulary_unit::FormularyFolder {
        formulary_folder_subfolder: formulary_folder.formulary_folder_subfolder.clone(),
        formulary_folder_sibling: formulary_folder.formulary_folder_sibling.clone(),
        formulary_folder_custom: formulary_folder.formulary_folder_custom.clone(),
    }
}

fn formulary_stream_convert(formulary_stream: formulary_unit::FormularyStream) -> FormularyStream {
    FormularyStream {
        formulary_stream_selection: formulary_stream.formulary_stream_selection,
        formulary_stream_mode: formulary_stream.formulary_stream_mode,
        formulary_stream_encoder: formulary_stream.formulary_stream_encoder,
        formulary_stream_rate: formulary_stream.formulary_stream_rate,
        formulary_stream_quality: formulary_stream.formulary_stream_quality,
        formulary_stream_speed: formulary_stream.formulary_stream_speed,
        formulary_stream_option: formulary_stream.formulary_stream_option,
    }
}

fn formulary_stream_build(formulary_stream: &FormularyStream) -> formulary_unit::FormularyStream {
    formulary_unit::FormularyStream {
        formulary_stream_selection: formulary_stream.formulary_stream_selection.clone(),
        formulary_stream_mode: formulary_stream.formulary_stream_mode.clone(),
        formulary_stream_encoder: formulary_stream.formulary_stream_encoder.clone(),
        formulary_stream_rate: formulary_stream.formulary_stream_rate.clone(),
        formulary_stream_quality: formulary_stream.formulary_stream_quality.clone(),
        formulary_stream_speed: formulary_stream.formulary_stream_speed.clone(),
        formulary_stream_option: formulary_stream.formulary_stream_option.clone(),
    }
}

fn formulary_video_convert(formulary_video: formulary_unit::FormularyVideo) -> FormularyVideo {
    FormularyVideo {
        formulary_video_stream: formulary_stream_convert(formulary_video.formulary_video_stream),
        formulary_video_size: formulary_video.formulary_video_size,
        formulary_video_reactivity: formulary_video.formulary_video_reactivity,
        formulary_video_framerate: formulary_video.formulary_video_framerate,
        formulary_video_pixel: formulary_video.formulary_video_pixel,
    }
}

fn formulary_video_build(formulary_video: &FormularyVideo) -> formulary_unit::FormularyVideo {
    formulary_unit::FormularyVideo {
        formulary_video_stream: formulary_stream_build(&formulary_video.formulary_video_stream),
        formulary_video_size: formulary_video.formulary_video_size.clone(),
        formulary_video_reactivity: formulary_video.formulary_video_reactivity,
        formulary_video_framerate: formulary_video.formulary_video_framerate.clone(),
        formulary_video_pixel: formulary_video.formulary_video_pixel.clone(),
    }
}

fn formulary_audio_convert(formulary_audio: formulary_unit::FormularyAudio) -> FormularyAudio {
    FormularyAudio {
        formulary_audio_stream: formulary_stream_convert(formulary_audio.formulary_audio_stream),
        formulary_audio_sample: formulary_audio.formulary_audio_sample,
        formulary_audio_channel: formulary_audio.formulary_audio_channel,
    }
}

fn formulary_audio_build(formulary_audio: &FormularyAudio) -> formulary_unit::FormularyAudio {
    formulary_unit::FormularyAudio {
        formulary_audio_stream: formulary_stream_build(&formulary_audio.formulary_audio_stream),
        formulary_audio_sample: formulary_audio.formulary_audio_sample.clone(),
        formulary_audio_channel: formulary_audio.formulary_audio_channel.clone(),
    }
}

fn formulary_encoding_convert(
    formulary_encoding: formulary_unit::FormularyEncoding,
) -> FormularyEncoding {
    FormularyEncoding {
        formulary_encoding_pattern: formulary_encoding.formulary_encoding_pattern,
        formulary_encoding_container: formulary_encoding.formulary_encoding_container,
        formulary_encoding_extension: formulary_encoding.formulary_encoding_extension,
        formulary_encoding_location: formulary_encoding.formulary_encoding_location,
        formulary_encoding_folder: formulary_encoding.formulary_encoding_folder,
        formulary_encoding_video: formulary_video_convert(
            formulary_encoding.formulary_encoding_video,
        ),
        formulary_encoding_audio: formulary_audio_convert(
            formulary_encoding.formulary_encoding_audio,
        ),
        formulary_encoding_profile: formulary_encoding.formulary_encoding_profile,
        formulary_encoding_collision: formulary_encoding.formulary_encoding_collision,
        formulary_encoding_suffix: formulary_encoding.formulary_encoding_suffix,
    }
}

fn formulary_encoding_build(
    formulary_encoding: &FormularyEncoding,
) -> formulary_unit::FormularyEncoding {
    formulary_unit::FormularyEncoding {
        formulary_encoding_pattern: formulary_encoding.formulary_encoding_pattern.clone(),
        formulary_encoding_container: formulary_encoding.formulary_encoding_container.clone(),
        formulary_encoding_extension: formulary_encoding.formulary_encoding_extension.clone(),
        formulary_encoding_location: formulary_encoding.formulary_encoding_location.clone(),
        formulary_encoding_folder: formulary_encoding.formulary_encoding_folder.clone(),
        formulary_encoding_video: formulary_video_build(
            &formulary_encoding.formulary_encoding_video,
        ),
        formulary_encoding_audio: formulary_audio_build(
            &formulary_encoding.formulary_encoding_audio,
        ),
        formulary_encoding_profile: formulary_encoding.formulary_encoding_profile.clone(),
        formulary_encoding_collision: formulary_encoding.formulary_encoding_collision.clone(),
        formulary_encoding_suffix: formulary_encoding.formulary_encoding_suffix.clone(),
    }
}
