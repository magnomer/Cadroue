use alloc::{format, string::String, vec::Vec};

use cadroue_domain::forge::contract::{ForgeDisposition, ForgeStatus, ForgeStrategy};
use cadroue_domain::notary::contract::{NotaryObservation, NotaryStream};
use cadroue_domain::preset::contract::PresetCollisionPolicy;

use super::contract::{
    WharfFitness, WharfInspection, WharfItem, WharfKind, WharfMedia, WharfMergeMeasurement,
    WharfPolicy, WharfPreparation, WharfPresence, WharfRefusal, WharfStream, WharfTarget,
};
use super::conversion::wharf_word_read;
use super::merge::{WharfMergeSource, wharf_merge_validate};
use super::placement::wharf_codec_format;

pub(super) struct WharfPreflightInput<'input> {
    pub(super) wharf_item: &'input WharfItem,
    pub(super) wharf_inspection: WharfInspection,
    pub(super) wharf_source_presence: bool,
    pub(super) wharf_merge_status: ForgeStatus,
    pub(super) wharf_input_equality: bool,
    pub(super) wharf_video_refusal: Option<&'input str>,
    pub(super) wharf_audio_refusal: Option<&'input str>,
    pub(super) wharf_track_refusal: Option<String>,
    pub(super) wharf_merge_sources: Vec<WharfMergeSource>,
    pub(super) wharf_media: Option<WharfMedia>,
    pub(super) wharf_bytes: Vec<i64>,
}

pub(super) fn wharf_inspection_build(
    wharf_item: &WharfItem,
    wharf_target: &WharfTarget,
    wharf_folder: String,
    wharf_extension: &str,
    wharf_collision: PresetCollisionPolicy,
) -> WharfInspection {
    WharfInspection {
        wharf_inspection_folder: wharf_folder,
        wharf_inspection_base: String::from(wharf_target.wharf_target_base.trim()),
        wharf_inspection_extension: String::from(wharf_extension),
        wharf_inspection_suffix: String::from(wharf_item.wharf_output.wharf_encoding_suffix.trim()),
        wharf_inspection_policy: match wharf_collision {
            PresetCollisionPolicy::PresetCollisionOutput => WharfPolicy::WharfOutputPolicy,
            PresetCollisionPolicy::PresetCollisionSource => WharfPolicy::WharfExistingPolicy,
            PresetCollisionPolicy::PresetCollisionReplacement => WharfPolicy::WharfOverwritePolicy,
        },
        wharf_inspection_output: String::new(),
        wharf_inspection_work: wharf_item.wharf_identity,
        wharf_inspection_sources: core::iter::once(&wharf_item.wharf_source)
            .chain(&wharf_item.wharf_merge_sources)
            .filter(|wharf_path| !wharf_path.trim().is_empty())
            .cloned()
            .collect(),
    }
}

pub(super) fn wharf_preparation_build(
    wharf_input: WharfPreflightInput<'_>,
) -> Result<WharfPreparation, WharfRefusal> {
    wharf_preflight_validate(&wharf_input)?;
    let wharf_measurement = (!wharf_input.wharf_merge_sources.is_empty()).then(|| {
        let wharf_seconds =
            wharf_input
                .wharf_merge_sources
                .iter()
                .try_fold(0.0, |wharf_total, wharf_entry| {
                    let wharf_span = wharf_entry.wharf_merge_source.wharf_source_duration;
                    (wharf_span > 0.0).then_some(wharf_total + wharf_span)
                });
        WharfMergeMeasurement {
            wharf_merge_seconds: wharf_seconds,
            wharf_merge_bytes: wharf_input.wharf_bytes,
            wharf_merge_media: wharf_input.wharf_media,
        }
    });
    Ok(WharfPreparation {
        wharf_preparation_registry: Default::default(),
        wharf_preparation_measurement: wharf_measurement,
        wharf_preparation_inspection: wharf_input.wharf_inspection,
        wharf_preparation_sources: wharf_input
            .wharf_merge_sources
            .into_iter()
            .map(|wharf_entry| wharf_entry.wharf_merge_source)
            .collect(),
    })
}

pub(super) fn wharf_fitness_read(
    wharf_item: &WharfItem,
    wharf_container: &str,
    wharf_status: &ForgeStatus,
    wharf_sources: &[WharfMergeSource],
    wharf_observation: Option<&NotaryObservation>,
) -> WharfFitness {
    if wharf_item.wharf_kind == WharfKind::WharfKindDivision
        && let Some(wharf_tracks) = wharf_item.wharf_tracks.as_deref()
    {
        let Some(wharf_observation) = wharf_observation else {
            return WharfFitness::default();
        };
        let mut wharf_fitness_tracks = Vec::new();
        for wharf_track in wharf_tracks {
            let Some(wharf_stream) =
                wharf_observation
                    .notary_observation_streams
                    .iter()
                    .find(|wharf_entry| {
                        wharf_entry.notary_stream_index == wharf_track.wharf_track_index
                    })
            else {
                return wharf_fitness_build(format!(
                    "The selected {} track {} is missing from the source; reselect the tracks.",
                    wharf_word_read(wharf_track.wharf_track_stream),
                    wharf_track.wharf_track_index
                ));
            };
            let wharf_actual_stream = match wharf_stream.notary_stream_kind {
                NotaryStream::NotaryStreamVideo => WharfStream::WharfStreamVideo,
                NotaryStream::NotaryStreamAudio => WharfStream::WharfStreamAudio,
            };
            if wharf_actual_stream != wharf_track.wharf_track_stream {
                return wharf_fitness_build(format!(
                    "The selected {} track {} is {} in the source; reselect the source tracks.",
                    wharf_word_read(wharf_track.wharf_track_stream),
                    wharf_track.wharf_track_index,
                    wharf_word_read(wharf_actual_stream)
                ));
            }
            let wharf_disposition = match wharf_track.wharf_track_stream {
                WharfStream::WharfStreamVideo => wharf_status.forge_status_video,
                WharfStream::WharfStreamAudio => wharf_status.forge_status_audio,
            };
            if wharf_disposition == ForgeDisposition::ForgeExclusion {
                return wharf_fitness_build(format!(
                    "The selected {} track {} is excluded by the preset; choose Copy or Encode.",
                    wharf_word_read(wharf_track.wharf_track_stream),
                    wharf_track.wharf_track_index
                ));
            }
            if wharf_disposition == ForgeDisposition::ForgeCopying && !wharf_container.is_empty() {
                let wharf_coding = match wharf_track.wharf_track_stream {
                    WharfStream::WharfStreamVideo => wharf_stream
                        .notary_stream_video
                        .as_ref()
                        .and_then(|wharf_value| wharf_value.notary_video_encoding.as_deref()),
                    WharfStream::WharfStreamAudio => wharf_stream
                        .notary_stream_audio
                        .as_ref()
                        .and_then(|wharf_value| wharf_value.notary_audio_encoding.as_deref()),
                }
                .filter(|wharf_coding| !wharf_coding.trim().is_empty());
                if let Some(wharf_coding) = wharf_coding {
                    wharf_fitness_tracks.push((*wharf_track, String::from(wharf_coding)));
                }
            }
        }
        return WharfFitness {
            wharf_fitness_tracks,
            ..WharfFitness::default()
        };
    }
    if wharf_container.is_empty() {
        return WharfFitness::default();
    }
    let wharf_video_copying = wharf_status.forge_status_video == ForgeDisposition::ForgeCopying;
    let wharf_audio_copying = wharf_status.forge_status_audio == ForgeDisposition::ForgeCopying;
    let wharf_limit = if wharf_status.forge_status_entirety {
        usize::MAX
    } else {
        1
    };
    if wharf_item.wharf_kind == WharfKind::WharfKindCombination {
        let wharf_fitness_audio = if wharf_audio_copying {
            wharf_sources
                .iter()
                .flat_map(|wharf_source| wharf_source.wharf_merge_tracks.iter().take(wharf_limit))
                .filter(|wharf_track| !wharf_track.wharf_track_coding.trim().is_empty())
                .map(|wharf_track| wharf_track.wharf_track_coding.clone())
                .collect()
        } else {
            Vec::new()
        };
        return WharfFitness {
            wharf_fitness_video: wharf_video_copying
                .then(|| {
                    wharf_sources
                        .iter()
                        .find(|wharf_source| !wharf_source.wharf_merge_coding.trim().is_empty())
                        .map(|wharf_source| wharf_source.wharf_merge_coding.clone())
                })
                .flatten(),
            wharf_fitness_audio,
            ..WharfFitness::default()
        };
    }
    let wharf_fitness_video = wharf_video_copying
        .then(|| {
            wharf_item
                .wharf_source_media
                .as_ref()
                .and_then(|wharf_media| wharf_media.wharf_media_coding.as_ref())
                .filter(|wharf_coding| !wharf_coding.trim().is_empty())
                .cloned()
        })
        .flatten();
    let wharf_fitness_audio = if wharf_audio_copying {
        match wharf_observation {
            Some(wharf_entry) => wharf_entry
                .notary_observation_streams
                .iter()
                .filter(|wharf_stream| {
                    wharf_stream.notary_stream_kind == NotaryStream::NotaryStreamAudio
                })
                .take(wharf_limit)
                .filter_map(|wharf_stream| wharf_stream.notary_stream_audio.as_ref())
                .filter_map(|wharf_audio| wharf_audio.notary_audio_encoding.as_deref())
                .filter(|wharf_coding| !wharf_coding.trim().is_empty())
                .map(String::from)
                .collect(),
            None => wharf_item
                .wharf_source_media
                .as_ref()
                .filter(|wharf_media| {
                    wharf_status.forge_status_entirety
                        && wharf_media.wharf_media_audio == WharfPresence::WharfPresenceExistence
                })
                .and_then(|wharf_media| wharf_media.wharf_audio_coding.as_deref())
                .filter(|wharf_coding| !wharf_coding.trim().is_empty())
                .map(String::from)
                .into_iter()
                .collect(),
        }
    } else {
        Vec::new()
    };
    WharfFitness {
        wharf_fitness_video,
        wharf_fitness_audio,
        ..WharfFitness::default()
    }
}

fn wharf_stream_validate(wharf_input: &WharfPreflightInput<'_>) -> Result<(), String> {
    let wharf_sources = &wharf_input.wharf_merge_sources;
    let wharf_status = wharf_input.wharf_merge_status;
    let wharf_video_flag = wharf_status.forge_status_video != ForgeDisposition::ForgeExclusion
        && wharf_sources
            .iter()
            .any(|wharf_member| wharf_member.wharf_merge_source.wharf_source_video);
    let wharf_track_limit = if wharf_status.forge_status_audio == ForgeDisposition::ForgeExclusion {
        0
    } else if wharf_status.forge_status_entirety {
        usize::MAX
    } else {
        1
    };
    let wharf_track_count = wharf_sources
        .iter()
        .map(|wharf_member| wharf_member.wharf_merge_tracks.len())
        .max()
        .unwrap_or_default()
        .min(wharf_track_limit);
    for wharf_member in wharf_sources {
        let wharf_source = &wharf_member.wharf_merge_source;
        let wharf_path = &wharf_source.wharf_source_path;
        if !(wharf_video_flag && wharf_source.wharf_source_video
            || wharf_track_count > 0 && wharf_source.wharf_source_audio)
        {
            return Err(format!(
                "No stream selected by the preset in merge source '{wharf_path}'."
            ));
        }
        if wharf_input.wharf_merge_status.forge_status_strategy == ForgeStrategy::ForgeStrategyGraph
            && ((wharf_video_flag && !wharf_source.wharf_source_video)
                || wharf_member.wharf_merge_tracks.len() < wharf_track_count)
            && wharf_source.wharf_source_duration <= 0.0
        {
            return Err(format!(
                "Cannot fill missing streams without a duration for '{wharf_path}'."
            ));
        }
    }
    Ok(())
}

fn wharf_preflight_validate(wharf_input: &WharfPreflightInput<'_>) -> Result<(), WharfRefusal> {
    if wharf_input.wharf_item.wharf_kind == WharfKind::WharfKindCombination {
        if wharf_input.wharf_item.wharf_merge_sources.is_empty()
            || wharf_input.wharf_item.wharf_source.trim().is_empty()
        {
            return Err(WharfRefusal::WharfRefusalFailure(String::from(
                "the merge has no source files (the stored job is incomplete or corrupt)",
            )));
        }
        wharf_stream_validate(wharf_input).map_err(WharfRefusal::WharfRefusalFailure)?;
    } else if !wharf_input.wharf_source_presence {
        return Err(WharfRefusal::WharfRefusalFailure(String::from(
            "Source file is missing.",
        )));
    }
    if wharf_input
        .wharf_inspection
        .wharf_inspection_folder
        .trim()
        .is_empty()
        || wharf_input
            .wharf_inspection
            .wharf_inspection_base
            .trim()
            .is_empty()
    {
        return Err(WharfRefusal::WharfRefusalFailure(String::from(
            "Output path is empty.",
        )));
    }
    if matches!(
        wharf_input.wharf_inspection.wharf_inspection_policy,
        WharfPolicy::WharfOverwritePolicy | WharfPolicy::WharfExistingPolicy
    ) && wharf_input.wharf_input_equality
    {
        return Err(WharfRefusal::WharfRefusalFailure(String::from(
            "the output path is the same as an input file; the source will not be overwritten",
        )));
    }
    if let Some(wharf_message) = &wharf_input.wharf_track_refusal {
        return Err(WharfRefusal::WharfRefusalFailure(wharf_message.clone()));
    }
    for (wharf_label, wharf_coding) in [
        ("video", wharf_input.wharf_video_refusal),
        ("audio", wharf_input.wharf_audio_refusal),
    ] {
        if let Some(wharf_coding) = wharf_coding {
            return Err(WharfRefusal::WharfRefusalFailure(wharf_codec_format(
                wharf_label,
                wharf_coding,
                &wharf_input.wharf_inspection.wharf_inspection_extension,
            )));
        }
    }
    if wharf_input.wharf_item.wharf_kind == WharfKind::WharfKindCombination {
        wharf_merge_validate(
            wharf_input.wharf_merge_status.forge_status_strategy,
            &wharf_input.wharf_merge_sources,
        )
        .map_err(WharfRefusal::WharfRefusalFailure)?;
    }
    Ok(())
}

pub(super) fn wharf_explicit_check(wharf_item: &WharfItem) -> bool {
    wharf_item.wharf_kind == WharfKind::WharfKindDivision && wharf_item.wharf_tracks.is_some()
}

pub(super) fn wharf_probe_check(
    wharf_item: &WharfItem,
    wharf_status: &ForgeStatus,
    wharf_source_presence: bool,
    wharf_inspection: &WharfInspection,
) -> bool {
    wharf_source_presence
        && wharf_item.wharf_kind != WharfKind::WharfKindCombination
        && ((wharf_status.forge_status_audio == ForgeDisposition::ForgeCopying
            && !wharf_inspection.wharf_inspection_extension.is_empty())
            || wharf_explicit_check(wharf_item))
}

fn wharf_fitness_build(wharf_message: String) -> WharfFitness {
    WharfFitness {
        wharf_fitness_refusal: Some(wharf_message),
        ..WharfFitness::default()
    }
}
