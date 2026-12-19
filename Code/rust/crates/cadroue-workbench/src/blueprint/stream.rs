use alloc::{
    format,
    string::{String, ToString},
};

use super::contract::{BlueprintContent, BlueprintStreamMode};
use crate::formulary::contract::FormularyEncoding;

fn blueprint_mode_read(blueprint_word: &str) -> BlueprintStreamMode {
    if blueprint_word.eq_ignore_ascii_case("Copy") {
        BlueprintStreamMode::BlueprintModeCopying
    } else if blueprint_word.eq_ignore_ascii_case("Exclude") {
        BlueprintStreamMode::BlueprintModeExclusion
    } else {
        BlueprintStreamMode::BlueprintModeConversion
    }
}

fn blueprint_mode_format(blueprint_mode: BlueprintStreamMode) -> String {
    String::from(match blueprint_mode {
        BlueprintStreamMode::BlueprintModeCopying => "Copy",
        BlueprintStreamMode::BlueprintModeConversion => "Encode",
        BlueprintStreamMode::BlueprintModeExclusion => "Exclude",
    })
}

fn blueprint_source_read(blueprint_word: &str) -> String {
    if blueprint_word.eq_ignore_ascii_case("Same as source") {
        String::new()
    } else {
        String::from(blueprint_word)
    }
}

fn blueprint_source_format(blueprint_word: &str) -> String {
    String::from(if blueprint_word.is_empty() {
        "Same as source"
    } else {
        blueprint_word
    })
}

pub(super) fn blueprint_stream_read(
    formulary_encoding: &FormularyEncoding,
    blueprint_content: &mut BlueprintContent,
) {
    let formulary_video = &formulary_encoding.formulary_encoding_video;
    let blueprint_video = &mut blueprint_content.blueprint_content_video;
    let blueprint_stream = &formulary_video.formulary_video_stream;
    blueprint_video.blueprint_video_mode = if blueprint_stream
        .formulary_stream_selection
        .eq_ignore_ascii_case("Exclude")
    {
        BlueprintStreamMode::BlueprintModeExclusion
    } else {
        blueprint_mode_read(&blueprint_stream.formulary_stream_mode)
    };
    blueprint_video.blueprint_video_encoder = blueprint_stream.formulary_stream_encoder.clone();
    blueprint_video.blueprint_video_rate = blueprint_stream.formulary_stream_rate.clone();
    blueprint_video.blueprint_video_quality = blueprint_stream.formulary_stream_quality.clone();
    blueprint_video.blueprint_video_speed = blueprint_stream.formulary_stream_speed.clone();
    let blueprint_size = formulary_video
        .formulary_video_size
        .split_once(['x', 'X', '×']);
    blueprint_video.blueprint_video_width =
        blueprint_size.and_then(|(blueprint_width, _)| blueprint_width.trim().parse().ok());
    blueprint_video.blueprint_video_height =
        blueprint_size.and_then(|(_, blueprint_height)| blueprint_height.trim().parse().ok());
    blueprint_video.blueprint_video_reactivity = formulary_video.formulary_video_reactivity;
    blueprint_video.blueprint_video_framerate =
        blueprint_source_read(&formulary_video.formulary_video_framerate);
    blueprint_video.blueprint_video_layout = formulary_video.formulary_video_pixel.clone();
    let formulary_audio = &formulary_encoding.formulary_encoding_audio;
    let blueprint_audio = &mut blueprint_content.blueprint_content_audio;
    let blueprint_stream = &formulary_audio.formulary_audio_stream;
    blueprint_audio.blueprint_audio_inclusion = !blueprint_stream
        .formulary_stream_selection
        .eq_ignore_ascii_case("Exclude");
    blueprint_audio.blueprint_audio_mode =
        blueprint_mode_read(&blueprint_stream.formulary_stream_mode);
    blueprint_audio.blueprint_audio_encoder = blueprint_stream.formulary_stream_encoder.clone();
    blueprint_audio.blueprint_audio_rate = blueprint_stream.formulary_stream_rate.clone();
    blueprint_audio.blueprint_audio_quality = blueprint_stream.formulary_stream_quality.clone();
    blueprint_audio.blueprint_audio_speed = blueprint_stream.formulary_stream_speed.clone();
    blueprint_audio.blueprint_audio_sample =
        formulary_audio.formulary_audio_sample.trim().parse().ok();
    blueprint_audio.blueprint_audio_channel =
        blueprint_source_read(&formulary_audio.formulary_audio_channel);
}

pub(super) fn blueprint_stream_apply(
    blueprint_content: &BlueprintContent,
    formulary_encoding: &mut FormularyEncoding,
) {
    let formulary_video = &mut formulary_encoding.formulary_encoding_video;
    let blueprint_video = &blueprint_content.blueprint_content_video;
    let blueprint_stream = &mut formulary_video.formulary_video_stream;
    blueprint_stream.formulary_stream_mode =
        blueprint_mode_format(blueprint_video.blueprint_video_mode);
    blueprint_stream.formulary_stream_selection = String::from(
        if blueprint_video.blueprint_video_mode == BlueprintStreamMode::BlueprintModeExclusion {
            "Exclude"
        } else {
            "Include"
        },
    );
    blueprint_stream
        .formulary_stream_encoder
        .clone_from(&blueprint_video.blueprint_video_encoder);
    blueprint_stream
        .formulary_stream_rate
        .clone_from(&blueprint_video.blueprint_video_rate);
    blueprint_stream
        .formulary_stream_quality
        .clone_from(&blueprint_video.blueprint_video_quality);
    blueprint_stream
        .formulary_stream_speed
        .clone_from(&blueprint_video.blueprint_video_speed);
    formulary_video.formulary_video_size = match (
        blueprint_video.blueprint_video_width,
        blueprint_video.blueprint_video_height,
    ) {
        (Some(blueprint_width), Some(blueprint_height)) => {
            format!("{blueprint_width}x{blueprint_height}")
        }
        _ => String::from("Same as source"),
    };
    formulary_video.formulary_video_reactivity = blueprint_video.blueprint_video_reactivity;
    formulary_video.formulary_video_framerate =
        blueprint_source_format(&blueprint_video.blueprint_video_framerate);
    formulary_video
        .formulary_video_pixel
        .clone_from(&blueprint_video.blueprint_video_layout);
    let formulary_audio = &mut formulary_encoding.formulary_encoding_audio;
    let blueprint_audio = &blueprint_content.blueprint_content_audio;
    let blueprint_stream = &mut formulary_audio.formulary_audio_stream;
    if !blueprint_audio.blueprint_audio_inclusion {
        blueprint_stream.formulary_stream_selection = String::from("Exclude");
    } else if blueprint_stream
        .formulary_stream_selection
        .eq_ignore_ascii_case("Exclude")
    {
        blueprint_stream.formulary_stream_selection = String::from("Include first audio track");
    }
    blueprint_stream.formulary_stream_mode =
        blueprint_mode_format(blueprint_audio.blueprint_audio_mode);
    blueprint_stream
        .formulary_stream_encoder
        .clone_from(&blueprint_audio.blueprint_audio_encoder);
    blueprint_stream
        .formulary_stream_rate
        .clone_from(&blueprint_audio.blueprint_audio_rate);
    blueprint_stream
        .formulary_stream_quality
        .clone_from(&blueprint_audio.blueprint_audio_quality);
    blueprint_stream
        .formulary_stream_speed
        .clone_from(&blueprint_audio.blueprint_audio_speed);
    formulary_audio.formulary_audio_sample = blueprint_audio
        .blueprint_audio_sample
        .as_ref()
        .map_or_else(|| String::from("Same as source"), ToString::to_string);
    formulary_audio.formulary_audio_channel =
        blueprint_source_format(&blueprint_audio.blueprint_audio_channel);
}
