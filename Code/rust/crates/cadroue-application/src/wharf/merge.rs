use alloc::{format, string::String, vec::Vec};

use cadroue_domain::forge::contract::ForgeStrategy;
use cadroue_domain::notary::contract::{
    NOTARY_SECOND_SCALE, NotaryObservation, NotaryRatio, NotarySize, NotarySource, NotaryStream,
    NotarySummary,
};

use super::contract::{WharfAudioTrack, WharfSource};

pub(super) struct WharfMergeTrack {
    pub(super) wharf_track_coding: String,
    wharf_track_sample: Option<u32>,
    wharf_track_channel: Option<u32>,
    wharf_track_layout: Option<String>,
    wharf_track_base: Option<(u32, u32)>,
}

struct WharfMergeStream {
    wharf_stream_index: u32,
    wharf_stream_kind: NotaryStream,
    wharf_stream_base: Option<(u32, u32)>,
}

pub(super) struct WharfMergeSource {
    pub(super) wharf_merge_source: WharfSource,
    pub(super) wharf_merge_coding: String,
    wharf_merge_base: Option<(u32, u32)>,
    pub(super) wharf_merge_tracks: Vec<WharfMergeTrack>,
    wharf_merge_streams: Vec<WharfMergeStream>,
}

pub(super) fn wharf_source_create(wharf_path: &str) -> NotarySource {
    NotarySource {
        notary_source_path: String::from(wharf_path),
    }
}

pub(super) fn wharf_source_build(
    wharf_path: &str,
    wharf_observation: &NotaryObservation,
) -> WharfMergeSource {
    let wharf_streams = &wharf_observation.notary_observation_streams;
    let wharf_video_entry = wharf_streams
        .iter()
        .find(|wharf_stream| wharf_stream.notary_stream_kind == NotaryStream::NotaryStreamVideo);
    let wharf_video =
        wharf_video_entry.and_then(|wharf_stream| wharf_stream.notary_stream_video.as_ref());
    let mut wharf_merge_tracks = Vec::new();
    let mut wharf_source_track = Vec::new();
    let mut wharf_merge_streams = Vec::with_capacity(wharf_streams.len());
    for wharf_stream in wharf_streams {
        let wharf_base = wharf_ratio_read(wharf_stream.notary_stream_timing.notary_timing_base);
        if wharf_stream.notary_stream_kind == NotaryStream::NotaryStreamAudio
            && let Some(wharf_audio) = wharf_stream.notary_stream_audio.as_ref()
        {
            wharf_merge_tracks.push(WharfMergeTrack {
                wharf_track_coding: wharf_audio
                    .notary_audio_encoding
                    .clone()
                    .unwrap_or_default(),
                wharf_track_sample: wharf_audio.notary_audio_rate,
                wharf_track_channel: wharf_audio.notary_audio_channel,
                wharf_track_layout: wharf_audio.notary_audio_layout.clone(),
                wharf_track_base: wharf_base,
            });
            wharf_source_track.push(WharfAudioTrack {
                wharf_track_sample: wharf_audio.notary_audio_rate,
                wharf_track_channel: wharf_audio.notary_audio_channel,
                wharf_track_layout: wharf_audio.notary_audio_layout.clone(),
            });
        }
        wharf_merge_streams.push(WharfMergeStream {
            wharf_stream_index: wharf_stream.notary_stream_index,
            wharf_stream_kind: wharf_stream.notary_stream_kind,
            wharf_stream_base: wharf_base,
        });
    }
    let wharf_first_track = wharf_source_track.first();
    WharfMergeSource {
        wharf_merge_source: WharfSource {
            wharf_source_path: String::from(wharf_path),
            wharf_source_video: wharf_video.is_some(),
            wharf_source_width: wharf_video.and_then(|wharf_entry| wharf_entry.notary_video_width),
            wharf_source_height: wharf_video
                .and_then(|wharf_entry| wharf_entry.notary_video_height),
            wharf_source_rate: wharf_rate_read(
                wharf_video.and_then(|wharf_entry| wharf_entry.notary_video_rate),
            ),
            wharf_source_pixel: wharf_video
                .and_then(|wharf_entry| wharf_entry.notary_video_pixel.clone())
                .unwrap_or_default(),
            wharf_source_audio: !wharf_source_track.is_empty(),
            wharf_source_sample: wharf_first_track
                .and_then(|wharf_track| wharf_track.wharf_track_sample),
            wharf_source_channel: wharf_first_track
                .and_then(|wharf_track| wharf_track.wharf_track_channel),
            wharf_source_layout: wharf_first_track
                .and_then(|wharf_track| wharf_track.wharf_track_layout.clone()),
            wharf_source_track,
            wharf_source_duration: 0.0,
        },
        wharf_merge_coding: wharf_video
            .and_then(|wharf_entry| wharf_entry.notary_video_encoding.clone())
            .unwrap_or_default(),
        wharf_merge_base: wharf_video_entry.and_then(|wharf_stream| {
            wharf_ratio_read(wharf_stream.notary_stream_timing.notary_timing_base)
        }),
        wharf_merge_tracks,
        wharf_merge_streams,
    }
}

pub(super) fn wharf_summary_apply(
    wharf_entry: &mut WharfMergeSource,
    wharf_summary: &NotarySummary,
) {
    let wharf_source = &mut wharf_entry.wharf_merge_source;
    let (wharf_summary_width, wharf_summary_height) = match wharf_summary.notary_summary_size {
        NotarySize::NotarySizeDimensions {
            notary_size_width,
            notary_size_height,
        } => (Some(notary_size_width), Some(notary_size_height)),
        NotarySize::NotarySizeMultiplicity {
            notary_size_width,
            notary_size_height,
        } => (notary_size_width, notary_size_height),
        _ => (None, None),
    };
    wharf_source.wharf_source_width = wharf_summary_width.or(wharf_source.wharf_source_width);
    wharf_source.wharf_source_height = wharf_summary_height.or(wharf_source.wharf_source_height);
    wharf_source.wharf_source_duration = wharf_summary
        .notary_summary_duration
        .map_or(0.0, |wharf_duration| {
            wharf_duration as f64 * NOTARY_SECOND_SCALE
        });
}

fn wharf_rate_read(wharf_ratio: Option<NotaryRatio>) -> Option<f64> {
    wharf_ratio
        .filter(|wharf_entry| wharf_entry.notary_rational_denominator > 0)
        .map(|wharf_entry| {
            wharf_entry.notary_rational_numerator as f64
                / wharf_entry.notary_rational_denominator as f64
        })
}

pub(super) fn wharf_merge_validate(
    wharf_strategy: ForgeStrategy,
    wharf_sources: &[WharfMergeSource],
) -> Result<(), String> {
    if wharf_strategy == ForgeStrategy::ForgeStrategyJoin
        && let Some((wharf_head, wharf_peers)) = wharf_sources.split_first()
    {
        for wharf_rule in [wharf_video_match, wharf_audio_match, wharf_topology_match] {
            for wharf_peer in wharf_peers {
                wharf_rule(wharf_head, wharf_peer).map_err(|wharf_detail| {
                    format!(
                        "{}: {wharf_detail}",
                        wharf_peer.wharf_merge_source.wharf_source_path
                    )
                })?;
            }
        }
    }
    Ok(())
}

fn wharf_video_match(
    wharf_head: &WharfMergeSource,
    wharf_peer: &WharfMergeSource,
) -> Result<(), String> {
    let wharf_head_source = &wharf_head.wharf_merge_source;
    let wharf_peer_source = &wharf_peer.wharf_merge_source;
    if wharf_head_source.wharf_source_video != wharf_peer_source.wharf_source_video {
        return Err(wharf_join_format(
            "matching video streams across all clips (video presence differs)",
        ));
    }
    if !wharf_head_source.wharf_source_video {
        return Ok(());
    }
    wharf_label_match(
        &wharf_head.wharf_merge_coding,
        &wharf_peer.wharf_merge_coding,
        "video codecs",
    )?;
    if wharf_head_source.wharf_source_width != wharf_peer_source.wharf_source_width
        || wharf_head_source.wharf_source_height != wharf_peer_source.wharf_source_height
    {
        return Err(wharf_join_format(
            "matching video resolutions across all clips",
        ));
    }
    let wharf_rate_mismatch = match (
        wharf_head_source.wharf_source_rate,
        wharf_peer_source.wharf_source_rate,
    ) {
        (Some(wharf_first_rate), Some(wharf_other_rate)) => {
            (wharf_first_rate - wharf_other_rate).abs() > 0.01
        }
        (None, None) => false,
        _ => true,
    };
    if wharf_rate_mismatch {
        return Err(wharf_join_format("matching frame rates across all clips"));
    }
    wharf_label_match(
        &wharf_head_source.wharf_source_pixel,
        &wharf_peer_source.wharf_source_pixel,
        "pixel formats",
    )?;
    wharf_base_match(
        wharf_head.wharf_merge_base,
        wharf_peer.wharf_merge_base,
        "video time bases",
    )
}

fn wharf_audio_match(
    wharf_head: &WharfMergeSource,
    wharf_peer: &WharfMergeSource,
) -> Result<(), String> {
    if wharf_head.wharf_merge_source.wharf_source_audio
        != wharf_peer.wharf_merge_source.wharf_source_audio
    {
        return Err(wharf_join_format(
            "matching audio streams across all clips (audio presence differs)",
        ));
    }
    if !wharf_head.wharf_merge_source.wharf_source_audio {
        return Ok(());
    }
    wharf_count_match(
        wharf_head.wharf_merge_tracks.len(),
        wharf_peer.wharf_merge_tracks.len(),
        "audio track counts",
    )?;
    for (wharf_head_track, wharf_peer_track) in wharf_head
        .wharf_merge_tracks
        .iter()
        .zip(&wharf_peer.wharf_merge_tracks)
    {
        wharf_label_match(
            &wharf_head_track.wharf_track_coding,
            &wharf_peer_track.wharf_track_coding,
            "audio codecs",
        )?;
        if wharf_head_track.wharf_track_sample != wharf_peer_track.wharf_track_sample {
            return Err(wharf_join_format(
                "matching audio sample rates across all clips",
            ));
        }
        if wharf_head_track.wharf_track_channel != wharf_peer_track.wharf_track_channel {
            return Err(wharf_join_format(
                "matching audio channel counts across all clips",
            ));
        }
        if let (Some(wharf_head_layout), Some(wharf_peer_layout)) = (
            &wharf_head_track.wharf_track_layout,
            &wharf_peer_track.wharf_track_layout,
        ) {
            wharf_label_match(
                wharf_head_layout,
                wharf_peer_layout,
                "audio channel layouts",
            )?;
        }
        wharf_base_match(
            wharf_head_track.wharf_track_base,
            wharf_peer_track.wharf_track_base,
            "audio time bases",
        )?;
    }
    Ok(())
}

fn wharf_topology_match(
    wharf_head: &WharfMergeSource,
    wharf_peer: &WharfMergeSource,
) -> Result<(), String> {
    wharf_count_match(
        wharf_head.wharf_merge_streams.len(),
        wharf_peer.wharf_merge_streams.len(),
        "stream counts",
    )?;
    for (wharf_head_entry, wharf_peer_entry) in wharf_head
        .wharf_merge_streams
        .iter()
        .zip(&wharf_peer.wharf_merge_streams)
    {
        if wharf_head_entry.wharf_stream_index != wharf_peer_entry.wharf_stream_index
            || wharf_head_entry.wharf_stream_kind != wharf_peer_entry.wharf_stream_kind
        {
            return Err(wharf_join_format(
                "matching stream order and indices across all clips",
            ));
        }
        wharf_base_match(
            wharf_head_entry.wharf_stream_base,
            wharf_peer_entry.wharf_stream_base,
            "stream time bases",
        )?;
    }
    Ok(())
}

fn wharf_label_match(wharf_head: &str, wharf_peer: &str, wharf_label: &str) -> Result<(), String> {
    if wharf_head.eq_ignore_ascii_case(wharf_peer) {
        return Ok(());
    }
    Err(format!(
        "Concat merge requires matching {wharf_label} ('{wharf_head}' vs '{wharf_peer}'); \
         choose a Re-encode preset."
    ))
}

fn wharf_base_match(
    wharf_head: Option<(u32, u32)>,
    wharf_peer: Option<(u32, u32)>,
    wharf_label: &str,
) -> Result<(), String> {
    if wharf_head == wharf_peer {
        return Ok(());
    }
    Err(format!(
        "Concat merge requires matching {wharf_label} ('{}' vs '{}'); choose a Re-encode preset.",
        wharf_base_format(wharf_head),
        wharf_base_format(wharf_peer)
    ))
}

fn wharf_count_match(
    wharf_head: usize,
    wharf_peer: usize,
    wharf_label: &str,
) -> Result<(), String> {
    if wharf_head == wharf_peer {
        return Ok(());
    }
    Err(format!(
        "Concat merge requires matching {wharf_label} ({wharf_head} vs {wharf_peer}); \
         choose a Re-encode preset."
    ))
}

fn wharf_join_format(wharf_detail: &str) -> String {
    format!("Concat merge requires {wharf_detail}; choose a Re-encode preset.")
}

fn wharf_ratio_read(wharf_ratio: Option<NotaryRatio>) -> Option<(u32, u32)> {
    wharf_ratio.map(|wharf_value| {
        (
            wharf_value.notary_rational_numerator,
            wharf_value.notary_rational_denominator,
        )
    })
}

fn wharf_base_format(wharf_ratio: Option<(u32, u32)>) -> String {
    wharf_ratio.map_or_else(
        || String::from("unknown"),
        |(wharf_numerator, wharf_denominator)| format!("{wharf_numerator}/{wharf_denominator}"),
    )
}
