use alloc::{string::String, vec::Vec};
use core::num::NonZeroU32;

use crate::outfitter::contract::{
    GrammarianControl, GrammarianDescription, GrammarianField, GrammarianMode, GrammarianQuality,
    GrammarianScale,
};

pub(super) type GrammarianRow = (&'static str, &'static str, f64, f64, f64, &'static str);

pub(super) const fn grammarian_plain_create(
    grammarian_token: &'static str,
    grammarian_argument: &'static str,
) -> GrammarianRow {
    (grammarian_token, "", 0.0, 0.0, 0.0, grammarian_argument)
}

pub(super) fn grammarian_description_build(
    grammarian_speed: Option<&str>,
    grammarian_rows: &[GrammarianRow],
) -> GrammarianDescription {
    GrammarianDescription {
        grammarian_description_modes: grammarian_rows
            .iter()
            .map(
                |&(
                    grammarian_token,
                    grammarian_option,
                    grammarian_default,
                    grammarian_minimum,
                    grammarian_maximum,
                    grammarian_argument,
                )| {
                    let grammarian_quality = if grammarian_option.is_empty() {
                        None
                    } else if let Some((grammarian_flag, grammarian_bitrate)) =
                        grammarian_option.split_once(' ')
                    {
                        Some(GrammarianQuality {
                            grammarian_quality_option: String::from(grammarian_flag),
                            grammarian_quality_control:
                                GrammarianControl::GrammarianControlBitrate {
                                    grammarian_control_default: String::from(grammarian_bitrate),
                                    grammarian_control_minimum: grammarian_minimum,
                                    grammarian_control_maximum: grammarian_maximum,
                                },
                        })
                    } else {
                        Some(GrammarianQuality {
                            grammarian_quality_option: String::from(grammarian_option),
                            grammarian_quality_control: GrammarianControl::GrammarianControlScale(
                                GrammarianScale {
                                    grammarian_scale_default: grammarian_default,
                                },
                            ),
                        })
                    };
                    let grammarian_conflicts = grammarian_conflicts_build(
                        grammarian_quality.as_ref().map(|grammarian_entry| {
                            grammarian_entry.grammarian_quality_option.as_str()
                        }),
                        grammarian_speed,
                        grammarian_argument,
                    );
                    let grammarian_pass = if grammarian_token == "Two-pass bitrate" {
                        NonZeroU32::MIN.saturating_add(1)
                    } else {
                        NonZeroU32::MIN
                    };
                    GrammarianMode {
                        grammarian_mode_token: String::from(grammarian_token),
                        grammarian_mode_pass: grammarian_pass,
                        grammarian_mode_quality: grammarian_quality,
                        grammarian_mode_argument: String::from(grammarian_argument),
                        grammarian_mode_conflicts: grammarian_conflicts,
                    }
                },
            )
            .collect(),
        grammarian_description_speed: grammarian_speed.map(|grammarian_token| GrammarianField {
            grammarian_field_token: String::from(grammarian_token),
        }),
    }
}

pub(super) fn grammarian_mode_find<'grammarian>(
    grammarian_description: &'grammarian GrammarianDescription,
    grammarian_token: &str,
) -> Option<&'grammarian GrammarianMode> {
    let grammarian_fallback = grammarian_description
        .grammarian_description_modes
        .first()?;
    if grammarian_token.is_empty() {
        return Some(grammarian_fallback);
    }
    Some(
        grammarian_description
            .grammarian_description_modes
            .iter()
            .find(|grammarian_mode| grammarian_mode.grammarian_mode_token == grammarian_token)
            .unwrap_or(grammarian_fallback),
    )
}

pub(super) fn grammarian_conflicts_read(
    grammarian_mode: &GrammarianMode,
    grammarian_extras: &[(String, String)],
) -> Vec<String> {
    grammarian_extras
        .iter()
        .filter(|(grammarian_token, _)| {
            grammarian_mode
                .grammarian_mode_conflicts
                .iter()
                .any(|grammarian_conflict| grammarian_conflict == grammarian_token)
        })
        .map(|(grammarian_token, _)| grammarian_token.clone())
        .collect()
}

pub(super) fn grammarian_audio_read(grammarian_kiln: &str) -> GrammarianDescription {
    let grammarian_key = grammarian_kiln.trim().to_ascii_lowercase();
    if grammarian_key.starts_with("pcm_") || grammarian_key == "s302m" {
        return grammarian_description_build(None, &[grammarian_plain_create("Uncompressed", "")]);
    }
    match grammarian_key.as_str() {
        "aac" => grammarian_description_build(
            None,
            &[
                ("Target bitrate", "-b:a 192k", 0.0, 6.0, 512.0, ""),
                ("VBR quality (experimental)", "-q:a", 1.0, 0.1, 2.0, ""),
            ],
        ),
        "libfdk_aac" => grammarian_description_build(
            None,
            &[
                ("Target bitrate (CBR)", "-b:a 192k", 0.0, 6.0, 512.0, ""),
                ("VBR", "-vbr", 4.0, 1.0, 5.0, ""),
            ],
        ),
        "libmp3lame" => grammarian_description_build(
            None,
            &[
                ("VBR (quality)", "-q:a", 2.0, 0.0, 9.0, ""),
                ("ABR (average bitrate)", "-b:a 192k", 0.0, 8.0, 320.0, ""),
                ("CBR", "-b:a 192k", 0.0, 8.0, 320.0, ""),
            ],
        ),
        "libshine" => grammarian_single_create(None, "CBR", "-b:a 128k", 8.0, 320.0),
        "mp3_mf" => grammarian_single_create(None, "CBR", "-b:a 192k", 8.0, 320.0),
        "libopus" | "opus" => grammarian_single_create(
            Some("-compression_level"),
            "Target bitrate",
            "-b:a 128k",
            6.0,
            510.0,
        ),
        "libvorbis" => grammarian_description_build(
            None,
            &[
                ("VBR (quality)", "-q:a", 5.0, -1.0, 10.0, ""),
                ("Target bitrate", "-b:a 192k", 0.0, 6.0, 512.0, ""),
            ],
        ),
        "ac3" | "ac3_fixed" | "ac3_mf" => {
            grammarian_single_create(None, "Target bitrate (CBR)", "-b:a 448k", 32.0, 640.0)
        }
        "eac3" => grammarian_single_create(None, "Target bitrate (CBR)", "-b:a 384k", 32.0, 6144.0),
        "mp2" | "mp2fixed" | "libtwolame" => {
            grammarian_single_create(None, "Target bitrate (CBR)", "-b:a 384k", 32.0, 384.0)
        }
        "flac" | "wavpack" => grammarian_description_build(
            Some("-compression_level"),
            &[grammarian_plain_create("Lossless compression", "")],
        ),
        "alac" | "tta" | "truehd" | "mlp" => {
            grammarian_description_build(None, &[grammarian_plain_create("Lossless", "")])
        }
        _ => grammarian_single_create(None, "Target bitrate", "-b:a 192k", 6.0, 512.0),
    }
}

fn grammarian_single_create(
    grammarian_speed: Option<&str>,
    grammarian_token: &'static str,
    grammarian_option: &'static str,
    grammarian_minimum: f64,
    grammarian_maximum: f64,
) -> GrammarianDescription {
    grammarian_description_build(
        grammarian_speed,
        &[(
            grammarian_token,
            grammarian_option,
            0.0,
            grammarian_minimum,
            grammarian_maximum,
            "",
        )],
    )
}

fn grammarian_conflicts_build(
    grammarian_quality: Option<&str>,
    grammarian_speed: Option<&str>,
    grammarian_argument: &str,
) -> Vec<String> {
    let mut grammarian_conflicts = Vec::new();
    for grammarian_token in grammarian_quality
        .into_iter()
        .chain(grammarian_speed)
        .chain(
            grammarian_argument
                .split_whitespace()
                .step_by(2)
                .filter(|grammarian_part| grammarian_part.starts_with('-')),
        )
    {
        if !grammarian_conflicts
            .iter()
            .any(|grammarian_item| grammarian_item == grammarian_token)
        {
            grammarian_conflicts.push(String::from(grammarian_token));
        }
    }
    grammarian_conflicts
}
