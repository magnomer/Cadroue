use alloc::{format, string::String, vec::Vec};

use crate::forge::contract::job_process::{
    JobProcessAdjustment, JobProcessAudio, JobProcessChannel, JobProcessClip, JobProcessGraph,
    JobProcessTrack, JobProcessVideo,
};
use crate::forge::contract::{ForgeAudioTrack, ForgeSource};

use super::forge_pixel::forge_pixel_select;

pub(super) fn forge_graph_build(
    forge_sources: &[ForgeSource],
    forge_video: &mut JobProcessVideo,
    forge_audio: &JobProcessAudio,
) -> JobProcessGraph {
    let forge_clips: Vec<JobProcessClip> = forge_sources
        .iter()
        .map(|forge_source| JobProcessClip {
            job_clip_path: forge_source.forge_source_path.clone(),
            job_clip_video: forge_source.forge_source_video,
            job_clip_track: if !forge_source.forge_source_track.is_empty() {
                forge_source.forge_source_track.len()
            } else {
                usize::from(forge_source.forge_source_audio)
            },
            job_clip_duration: forge_source.forge_source_duration,
        })
        .collect();
    let job_graph_video = !matches!(forge_video, JobProcessVideo::JobVideoExclusion)
        && forge_clips
            .iter()
            .any(|forge_clip| forge_clip.job_clip_video);
    let forge_first_video = forge_sources
        .iter()
        .find(|forge_source| forge_source.forge_source_video);

    let (forge_scale, forge_picture_rate, forge_picture_pixel) = match forge_video {
        JobProcessVideo::JobVideoEncoding(forge_picture) if job_graph_video => {
            let forge_crop_flag =
                forge_picture
                    .job_picture_adjustments
                    .iter()
                    .any(|forge_adjustment| {
                        matches!(forge_adjustment, JobProcessAdjustment::JobCropAdjustment(_))
                    });
            let forge_quarter_turn = forge_picture
                .job_picture_adjustments
                .iter()
                .filter(|forge_adjustment| {
                    matches!(forge_adjustment, JobProcessAdjustment::JobTurnAdjustment(_))
                })
                .count()
                % 2
                == 1;
            let forge_scale = if forge_crop_flag {
                None
            } else {
                forge_picture
                    .job_picture_adjustments
                    .iter()
                    .find_map(|forge_adjustment| match forge_adjustment {
                        JobProcessAdjustment::JobScaleAdjustment {
                            job_scale_width,
                            job_scale_height,
                            job_scale_reaction,
                            ..
                        } if *job_scale_width > 0 && *job_scale_height > 0 => forge_scale_resolve(
                            *job_scale_width,
                            *job_scale_height,
                            *job_scale_reaction,
                            forge_quarter_turn,
                            forge_first_video,
                        ),
                        _ => None,
                    })
            };
            if forge_scale.is_some() {
                let mut forge_next_adjustments =
                    Vec::with_capacity(forge_picture.job_picture_adjustments.len());
                for forge_adjustment in forge_picture.job_picture_adjustments.drain(..) {
                    match forge_adjustment {
                        JobProcessAdjustment::JobScaleAdjustment {
                            job_scale_width,
                            job_scale_height,
                            job_scale_range,
                            ..
                        } if job_scale_width > 0 && job_scale_height > 0 => {
                            if let Some(forge_range_flag) = job_scale_range {
                                forge_next_adjustments.push(
                                    JobProcessAdjustment::JobRangeAdjustment(forge_range_flag),
                                );
                            }
                        }
                        JobProcessAdjustment::JobRatioAdjustment => {}
                        forge_adjustment => forge_next_adjustments.push(forge_adjustment),
                    }
                }
                forge_picture.job_picture_adjustments = forge_next_adjustments;
            }
            (
                forge_scale,
                forge_picture.job_picture_rate.take(),
                forge_picture.job_picture_pixel.take(),
            )
        }
        _ => (None, None, None),
    };
    let (forge_scale_width, forge_scale_height) = forge_scale.unzip();
    let job_graph_width = forge_scale_width
        .or_else(|| forge_first_video.and_then(|forge_source| forge_source.forge_source_width))
        .unwrap_or(1920);
    let job_graph_height = forge_scale_height
        .or_else(|| forge_first_video.and_then(|forge_source| forge_source.forge_source_height))
        .unwrap_or(1080);
    let job_graph_rate = forge_picture_rate.or_else(|| {
        forge_first_video
            .and_then(|forge_source| forge_source.forge_source_rate)
            .filter(|forge_rate| forge_rate.is_finite() && *forge_rate > 0.0)
            .map(|forge_rate| {
                let mut forge_word = format!("{forge_rate:.3}");
                let forge_length = forge_word.trim_end_matches('0').trim_end_matches('.').len();
                if forge_length == 0 {
                    format!("{forge_rate}")
                } else {
                    forge_word.truncate(forge_length);
                    forge_word
                }
            })
    });
    let job_graph_pixel = forge_pixel_select(
        forge_picture_pixel.as_deref(),
        forge_first_video.map(|forge_source| forge_source.forge_source_pixel.as_str()),
    );

    let job_graph_track = forge_track_build(forge_sources, &forge_clips, forge_audio);
    JobProcessGraph {
        job_graph_sources: forge_clips,
        job_graph_width,
        job_graph_height,
        job_graph_rate,
        job_graph_pixel,
        job_graph_video,
        job_graph_track,
    }
}

fn forge_scale_resolve(
    forge_width: i64,
    forge_height: i64,
    forge_reaction: bool,
    forge_quarter_turn: bool,
    forge_first_video: Option<&ForgeSource>,
) -> Option<(u32, u32)> {
    let (forge_target_width, forge_target_height) =
        if !forge_reaction || forge_width == forge_height {
            (forge_width as u32, forge_height as u32)
        } else {
            let (forge_source_width, forge_source_height) =
                forge_first_video.and_then(|forge_source| {
                    forge_source
                        .forge_source_width
                        .zip(forge_source.forge_source_height)
                })?;
            let (forge_oriented_width, forge_oriented_height) = if forge_quarter_turn {
                (forge_source_height, forge_source_width)
            } else {
                (forge_source_width, forge_source_height)
            };
            let forge_short_edge = forge_width.min(forge_height) as u32;
            let forge_long_edge = forge_width.max(forge_height) as u32;
            if forge_oriented_width >= forge_oriented_height {
                (forge_long_edge, forge_short_edge)
            } else {
                (forge_short_edge, forge_long_edge)
            }
        };
    if forge_quarter_turn {
        Some((forge_target_height, forge_target_width))
    } else {
        Some((forge_target_width, forge_target_height))
    }
}

fn forge_track_build(
    forge_sources: &[ForgeSource],
    forge_clips: &[JobProcessClip],
    forge_audio: &JobProcessAudio,
) -> Vec<JobProcessTrack> {
    let (forge_entirety, forge_sound_sample, forge_sound_channel) = match forge_audio {
        JobProcessAudio::JobAudioExclusion => return Vec::new(),
        JobProcessAudio::JobAudioCopying { job_audio_entirety } => {
            (*job_audio_entirety, None, None)
        }
        JobProcessAudio::JobAudioEncoding(forge_sound) => (
            forge_sound.job_sound_entirety,
            forge_sound
                .job_sound_sample
                .filter(|forge_sample| *forge_sample > 0)
                .map(|forge_sample| forge_sample as u32),
            forge_sound
                .job_sound_channel
                .as_ref()
                .and_then(forge_layout_resolve),
        ),
    };
    let forge_max_track = forge_clips
        .iter()
        .map(|forge_clip| forge_clip.job_clip_track)
        .max()
        .unwrap_or(0);
    if forge_max_track == 0 {
        return Vec::new();
    }
    let forge_track_count = if forge_entirety { forge_max_track } else { 1 };
    let forge_first_audio = forge_sources
        .iter()
        .find(|forge_source| forge_source.forge_source_audio);
    (0..forge_track_count)
        .map(|forge_track_index| {
            let forge_track_entry = forge_sources
                .iter()
                .find_map(|forge_source| forge_source.forge_source_track.get(forge_track_index));
            let forge_fallback = (forge_track_entry, forge_track_index, forge_first_audio);
            let job_track_sample = forge_sound_sample
                .or_else(|| {
                    forge_track_select(
                        forge_fallback,
                        |forge_entry| forge_entry.forge_track_sample,
                        |forge_source| forge_source.forge_source_sample,
                        |forge_sample| *forge_sample > 0,
                    )
                })
                .unwrap_or(48_000);
            let job_track_layout = forge_sound_channel
                .clone()
                .unwrap_or_else(|| forge_layout_read(forge_fallback));
            JobProcessTrack {
                job_track_sample,
                job_track_layout,
            }
        })
        .collect()
}

fn forge_track_select<'input, Item>(
    (forge_track_entry, forge_track_index, forge_first_audio): (
        Option<&'input ForgeAudioTrack>,
        usize,
        Option<&'input ForgeSource>,
    ),
    forge_entry_reader: impl FnOnce(&'input ForgeAudioTrack) -> Option<Item>,
    forge_source_reader: impl FnOnce(&'input ForgeSource) -> Option<Item>,
    forge_condition: impl Fn(&Item) -> bool,
) -> Option<Item> {
    forge_track_entry
        .and_then(forge_entry_reader)
        .filter(&forge_condition)
        .or_else(|| {
            (forge_track_index == 0)
                .then(|| {
                    forge_first_audio
                        .and_then(forge_source_reader)
                        .filter(forge_condition)
                })
                .flatten()
        })
}

fn forge_layout_resolve(forge_channel: &JobProcessChannel) -> Option<String> {
    match forge_channel {
        JobProcessChannel::JobChannelMono => Some(String::from("mono")),
        JobProcessChannel::JobChannelStereo => Some(String::from("stereo")),
        JobProcessChannel::JobChannelCount(forge_count) if *forge_count > 0 => {
            Some(forge_count_format(*forge_count as u32))
        }
        JobProcessChannel::JobChannelCount(_) => Some(String::from("stereo")),
        JobProcessChannel::JobChannelLayout(forge_layout) => {
            let forge_layout_word = forge_layout.trim();
            (!forge_layout_word.is_empty()).then(|| String::from(forge_layout_word))
        }
    }
}

fn forge_layout_read(
    forge_fallback: (Option<&ForgeAudioTrack>, usize, Option<&ForgeSource>),
) -> String {
    if let Some(forge_layout_word) = forge_track_select(
        forge_fallback,
        |forge_entry| forge_entry.forge_track_layout.as_deref().map(str::trim),
        |forge_source| forge_source.forge_source_layout.as_deref().map(str::trim),
        |forge_word| !forge_word.is_empty(),
    ) {
        return String::from(forge_layout_word);
    }
    let forge_channel_count = forge_track_select(
        forge_fallback,
        |forge_entry| forge_entry.forge_track_channel,
        |forge_source| forge_source.forge_source_channel,
        |forge_count| *forge_count > 0,
    );
    match forge_channel_count {
        Some(forge_count) => forge_count_format(forge_count),
        None => String::from("stereo"),
    }
}

fn forge_count_format(forge_count: u32) -> String {
    match forge_count {
        1 => String::from("mono"),
        2 => String::from("stereo"),
        6 => String::from("5.1"),
        8 => String::from("7.1"),
        forge_number => format!("{forge_number}c"),
    }
}
