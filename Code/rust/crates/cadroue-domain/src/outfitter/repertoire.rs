use alloc::{string::String, vec::Vec};

use crate::outfitter::contract::{
    RepertoireContainer, RepertoireFormatIssue, RepertoireFormatMode, RepertoireFormatSelection,
};

use super::OUTFITTER_SOURCE_WORD;

const REPERTOIRE_CONTAINERS: &[(&str, &[&str], &str)] = &[
    ("MP4", &["mp4", "m4v"], "mp4"),
    ("Matroska", &["mkv"], "matroska"),
    ("MOV", &["mov"], "mov"),
    ("WebM", &["webm"], "webm"),
    ("AVI", &["avi"], "avi"),
    ("MPEG-TS", &["ts", "m2ts", "mts"], "mpegts"),
    ("FLV", &["flv", "f4v"], "flv"),
    ("Ogg", &["ogv"], "ogg"),
];

const REPERTOIRE_FAMILIES: &[(&[&str], &str, &[&str])] = &[
    (
        &["h264", "avc"],
        "libx264",
        &["MP4", "Matroska", "MOV", "AVI", "MPEG-TS", "FLV"],
    ),
    (
        &["hevc", "h265"],
        "libx265",
        &["MP4", "Matroska", "MOV", "MPEG-TS"],
    ),
    (&["vvc", "h266"], "libvvenc", &["Matroska", "MPEG-TS"]),
    (&["av1"], "libaom-av1", &["MP4", "Matroska", "MOV", "WebM"]),
    (&["vp8"], "libvpx", &["Matroska", "WebM"]),
    (&["vp9"], "libvpx-vp9", &["MP4", "Matroska", "WebM"]),
    (&["mpeg4"], "mpeg4", &["MP4", "Matroska", "MOV", "AVI"]),
    (&["theora"], "libtheora", &["Matroska", "Ogg"]),
    (&["prores"], "prores_ks", &["Matroska", "MOV"]),
    (&["ffv1"], "ffv1", &["Matroska", "AVI"]),
    (&["mjpeg"], "mjpeg", &["MP4", "Matroska", "MOV", "AVI"]),
    (&["jpeg2000"], "jpeg2000", &["Matroska", "MOV", "AVI"]),
    (&["evc"], "libxeve", &["MP4", "Matroska"]),
    (&["avs2"], "libxavs2", &["Matroska"]),
    (&["apv"], "liboapv", &["MP4", "Matroska"]),
];

const REPERTOIRE_RAW_CONTAINERS: &[&str] = &["Matroska", "MOV", "AVI"];

const REPERTOIRE_AUDIO_FAMILIES: &[(&[&str], &[&str])] = &[
    (
        &["aac", "libfdk_aac", "aac_mf", "aac_at", "aac_latm"],
        &["MP4", "Matroska", "MOV", "MPEG-TS", "FLV", "AVI"],
    ),
    (
        &["mp3", "mp3float", "libmp3lame", "libshine", "mp3_mf"],
        &["MP4", "Matroska", "MOV", "AVI", "MPEG-TS", "FLV"],
    ),
    (
        &["mp2", "mp2float", "mp2fixed", "libtwolame"],
        &["Matroska", "MPEG-TS", "AVI"],
    ),
    (
        &["ac3", "ac3_fixed", "ac3_mf"],
        &["MP4", "Matroska", "MOV", "MPEG-TS", "AVI"],
    ),
    (&["eac3"], &["MP4", "Matroska", "MOV", "MPEG-TS"]),
    (&["opus", "libopus"], &["MP4", "Matroska", "WebM", "Ogg"]),
    (&["vorbis", "libvorbis"], &["Matroska", "WebM", "Ogg"]),
    (&["flac"], &["MP4", "Matroska", "Ogg"]),
    (&["alac", "alac_at"], &["MP4", "Matroska", "MOV"]),
    (&["truehd", "mlp"], &["Matroska", "MPEG-TS"]),
    (&["dts", "dca"], &["Matroska", "MOV", "MPEG-TS", "AVI"]),
    (&["wmav1", "wmav2"], &["Matroska", "AVI"]),
    (&["adpcm_swf"], &["FLV", "Matroska", "AVI"]),
    (&["adpcm_ima_qt"], &["MOV", "Matroska"]),
    (&["nellymoser"], &["FLV", "Matroska"]),
    (&["libspeex", "speex"], &["Ogg", "Matroska", "FLV"]),
    (
        &["libopencore_amrnb", "libvo_amrwbenc", "amr_nb", "amr_wb"],
        &["MP4", "MOV", "Matroska"],
    ),
    (
        &["libgsm", "libgsm_ms", "gsm", "gsm_ms"],
        &["Matroska", "AVI", "MOV"],
    ),
    (
        &[
            "wavpack",
            "tta",
            "sonic",
            "sonic_ls",
            "libilbc",
            "ilbc_at",
            "libcodec2",
            "liblc3",
            "g723_1",
            "comfortnoise",
            "aptx",
            "aptx_hd",
            "sbc",
            "dfpwm",
            "ra_144",
            "roq_dpcm",
        ],
        &["Matroska"],
    ),
];

pub(super) fn repertoire_formats_read() -> Vec<RepertoireContainer> {
    REPERTOIRE_CONTAINERS
        .iter()
        .map(|(repertoire_name, _, _)| RepertoireContainer {
            repertoire_container_name: String::from(*repertoire_name),
        })
        .collect()
}

pub(super) fn repertoire_format_resolve(
    repertoire_container: &str,
    repertoire_extension: &str,
) -> RepertoireFormatSelection {
    let (repertoire_format_mode, repertoire_extensions) =
        repertoire_format_read(repertoire_container);
    let (repertoire_format_extension, repertoire_format_issue) = match repertoire_format_mode {
        RepertoireFormatMode::RepertoireSourceMode => (
            "",
            (!repertoire_extension.is_empty()).then(|| {
                RepertoireFormatIssue::RepertoireSourceExtension(String::from(repertoire_extension))
            }),
        ),
        RepertoireFormatMode::RepertoireUnknownMode => (
            repertoire_extension,
            Some(RepertoireFormatIssue::RepertoireContainer),
        ),
        RepertoireFormatMode::RepertoireFixedMode if repertoire_extension.is_empty() => (
            repertoire_extensions.first().copied().unwrap_or_default(),
            None,
        ),
        RepertoireFormatMode::RepertoireFixedMode => {
            let repertoire_suffix = repertoire_extension
                .strip_prefix('.')
                .unwrap_or(repertoire_extension);
            match repertoire_extensions
                .iter()
                .copied()
                .find(|repertoire_item| repertoire_item.eq_ignore_ascii_case(repertoire_suffix))
            {
                Some(repertoire_suffix) => (repertoire_suffix, None),
                None => (
                    repertoire_extension,
                    Some(RepertoireFormatIssue::RepertoireExtension),
                ),
            }
        }
    };

    RepertoireFormatSelection {
        repertoire_format_mode,
        repertoire_format_extension: String::from(repertoire_format_extension),
        repertoire_extension_choices: repertoire_extensions
            .iter()
            .map(|repertoire_extension| String::from(*repertoire_extension))
            .collect(),
        repertoire_format_issue,
    }
}

pub(super) fn repertoire_muxer_resolve(
    repertoire_container: &str,
    repertoire_output_path: &str,
) -> String {
    if let Some((_, _, repertoire_muxer)) = repertoire_container_find(repertoire_container) {
        return String::from(*repertoire_muxer);
    }

    let repertoire_suffix = repertoire_suffix_read(repertoire_output_path);
    if repertoire_suffix.is_empty() {
        return String::new();
    }

    REPERTOIRE_CONTAINERS
        .iter()
        .find(|(_, repertoire_extensions, _)| {
            repertoire_token_match(repertoire_extensions, repertoire_suffix)
        })
        .map(|(_, _, repertoire_muxer)| String::from(*repertoire_muxer))
        .unwrap_or_default()
}

pub(super) fn repertoire_encoder_resolve(repertoire_probe_name: &str) -> Option<String> {
    repertoire_family_find(repertoire_probe_name)
        .map(|(_, repertoire_default, _)| String::from(*repertoire_default))
}

pub(super) fn repertoire_video_check(
    repertoire_probe_name: &str,
    repertoire_container: &str,
) -> bool {
    repertoire_container_check(repertoire_container, || {
        repertoire_family_find(repertoire_probe_name)
            .map(|(_, _, repertoire_containers)| *repertoire_containers)
    })
}

pub(super) fn repertoire_audio_check(
    repertoire_probe_name: &str,
    repertoire_container: &str,
) -> bool {
    repertoire_container_check(repertoire_container, || {
        repertoire_audio_find(repertoire_probe_name)
    })
}

pub(super) fn repertoire_audio_resolve(repertoire_input: &str) -> Option<String> {
    let repertoire_token = repertoire_name_read(repertoire_input);
    repertoire_audio_find(repertoire_token).map(|_| repertoire_token.to_ascii_lowercase())
}

pub(super) fn repertoire_name_read<'input>(repertoire_encoder_label: &'input str) -> &'input str {
    let repertoire_trimmed_label = repertoire_encoder_label.trim();
    if repertoire_trimmed_label.is_empty() {
        return "";
    }

    let repertoire_token = match repertoire_trimmed_label.rfind('/') {
        Some(repertoire_slash) => repertoire_trimmed_label
            .get(repertoire_slash + 1..)
            .unwrap_or_default()
            .trim(),
        None => repertoire_trimmed_label,
    };
    if repertoire_token.eq_ignore_ascii_case("libvpx-vp8") {
        return "libvpx";
    }

    repertoire_token
}

fn repertoire_container_check(
    repertoire_container: &str,
    repertoire_source: impl FnOnce() -> Option<&'static [&'static str]>,
) -> bool {
    let repertoire_trimmed_input = repertoire_container.trim();
    let repertoire_suffix = repertoire_trimmed_input
        .strip_prefix('.')
        .unwrap_or(repertoire_trimmed_input);
    let Some((repertoire_name, _, _)) =
        REPERTOIRE_CONTAINERS
            .iter()
            .find(|(repertoire_name, repertoire_extensions, _)| {
                repertoire_name.eq_ignore_ascii_case(repertoire_trimmed_input)
                    || repertoire_token_match(repertoire_extensions, repertoire_suffix)
            })
    else {
        return true;
    };
    repertoire_source().is_none_or(|repertoire_list| repertoire_list.contains(repertoire_name))
}

fn repertoire_token_match(repertoire_tokens: &[&str], repertoire_target: &str) -> bool {
    repertoire_tokens
        .iter()
        .any(|repertoire_token| repertoire_token.eq_ignore_ascii_case(repertoire_target))
}

fn repertoire_container_find(
    repertoire_container: &str,
) -> Option<&'static (&'static str, &'static [&'static str], &'static str)> {
    REPERTOIRE_CONTAINERS
        .iter()
        .find(|(repertoire_name, _, _)| *repertoire_name == repertoire_container)
}

fn repertoire_format_read(
    repertoire_container: &str,
) -> (RepertoireFormatMode, &'static [&'static str]) {
    if repertoire_container.is_empty() || repertoire_container == OUTFITTER_SOURCE_WORD {
        return (RepertoireFormatMode::RepertoireSourceMode, &[""]);
    }
    match repertoire_container_find(repertoire_container) {
        Some((_, repertoire_extensions, _)) => (
            RepertoireFormatMode::RepertoireFixedMode,
            repertoire_extensions,
        ),
        None => (RepertoireFormatMode::RepertoireUnknownMode, &[]),
    }
}

fn repertoire_suffix_read(repertoire_path: &str) -> &str {
    for (repertoire_index, repertoire_character) in repertoire_path.char_indices().rev() {
        match repertoire_character {
            '.' => {
                let (_, repertoire_suffix) = repertoire_path.split_at(repertoire_index + 1);
                return repertoire_suffix;
            }
            '/' | '\\' | ':' => return "",
            _ => {}
        }
    }

    ""
}

fn repertoire_family_find(
    repertoire_probe_name: &str,
) -> Option<&'static (
    &'static [&'static str],
    &'static str,
    &'static [&'static str],
)> {
    let repertoire_trimmed_name = repertoire_probe_name.trim();
    if repertoire_trimmed_name.is_empty() {
        return None;
    }

    REPERTOIRE_FAMILIES
        .iter()
        .find(|(repertoire_probes, _, _)| {
            repertoire_token_match(repertoire_probes, repertoire_trimmed_name)
        })
}

fn repertoire_audio_find(repertoire_probe_name: &str) -> Option<&'static [&'static str]> {
    let repertoire_trimmed_name = repertoire_probe_name.trim();
    if repertoire_trimmed_name.is_empty() {
        return None;
    }

    if repertoire_trimmed_name.eq_ignore_ascii_case("s302m")
        || repertoire_prefix_match(repertoire_trimmed_name, "pcm_")
    {
        return Some(REPERTOIRE_RAW_CONTAINERS);
    }

    if let Some((_, repertoire_containers)) =
        REPERTOIRE_AUDIO_FAMILIES
            .iter()
            .find(|(repertoire_tokens, _)| {
                repertoire_token_match(repertoire_tokens, repertoire_trimmed_name)
            })
    {
        return Some(repertoire_containers);
    }

    if repertoire_prefix_match(repertoire_trimmed_name, "adpcm_") {
        return Some(REPERTOIRE_RAW_CONTAINERS);
    }

    None
}

fn repertoire_prefix_match(repertoire_value: &str, repertoire_prefix: &str) -> bool {
    repertoire_value
        .get(..repertoire_prefix.len())
        .is_some_and(|repertoire_head| repertoire_head.eq_ignore_ascii_case(repertoire_prefix))
}
