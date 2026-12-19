use alloc::string::String;

use crate::waybill::contract::WaybillItem;

use super::ForgeVideoEvidence;

const FORGE_TWELVE_TOKENS: &[&str] = &[
    "p12", "p14", "p16", "p012", "p016", "gray12", "gray14", "gray16", "rgb48", "rgba64", "f16",
    "f32", "p212", "p216",
];

const FORGE_TEN_TOKENS: &[&str] = &[
    "p9", "p10", "p010", "gray9", "gray10", "nv20", "p210", "x2rgb10", "x2bgr10", "y210", "xv30",
];

const FORGE_ALPHA_TOKENS: &[&str] = &["yuva", "gbrap", "rgba", "bgra", "argb", "abgr", "ya"];

pub(super) fn forge_pixel_select(
    forge_primary_pixel: Option<&str>,
    forge_secondary_pixel: Option<&str>,
) -> String {
    forge_primary_pixel
        .into_iter()
        .chain(forge_secondary_pixel)
        .map(str::trim)
        .find(|forge_pixel| !forge_pixel.is_empty())
        .map_or_else(|| String::from("yuv420p"), String::from)
}

pub(super) fn forge_pixel_read(
    forge_item: &WaybillItem,
    forge_evidence: &ForgeVideoEvidence,
) -> String {
    let forge_pixel = forge_item
        .waybill_output
        .waybill_encoding_video
        .waybill_video_pixel
        .trim();
    if !forge_pixel.is_empty() && !forge_pixel.eq_ignore_ascii_case("Auto") {
        return String::from(forge_pixel);
    }

    let forge_encoder = forge_evidence
        .forge_video_evidence
        .outfitter_video_name
        .as_str();
    if let Some(forge_pixel) = match forge_encoder {
        "h264_qsv" => Some("nv12"),
        "libx264" | "libopenh264" | "h264_amf" | "h264_mf" | "h264_nvenc" | "hevc_mf"
        | "libvpx" | "libxvid" | "mpeg4" | "libtheora" | "libxavs2" => Some("yuv420p"),
        "libvvenc" => Some("yuv420p10le"),
        "mjpeg" => Some("yuvj420p"),
        _ => None,
    } {
        return String::from(forge_pixel);
    }

    let forge_source = forge_item
        .waybill_source_media
        .as_ref()
        .and_then(|forge_media| forge_media.notary_summary_pixel.as_deref())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    let forge_twelve_bit = FORGE_TWELVE_TOKENS
        .iter()
        .any(|forge_needle| forge_source.contains(forge_needle));
    let forge_depth = forge_twelve_bit
        || FORGE_TEN_TOKENS
            .iter()
            .any(|forge_needle| forge_source.contains(forge_needle));
    let forge_alpha = FORGE_ALPHA_TOKENS
        .iter()
        .any(|forge_needle| forge_source.starts_with(forge_needle));

    let forge_pixel = match forge_encoder {
        "hevc_qsv" | "av1_qsv" | "vp9_qsv" => {
            if forge_depth {
                "p010le"
            } else {
                "nv12"
            }
        }
        "hevc_amf" | "hevc_nvenc" | "av1_amf" | "av1_nvenc" => {
            if forge_depth {
                "p010le"
            } else {
                "yuv420p"
            }
        }
        "libx265" | "libaom-av1" | "libsvtav1" | "librav1e" | "libvpx-vp9" | "libxeve" => {
            if forge_depth {
                "yuv420p10le"
            } else {
                "yuv420p"
            }
        }
        "prores" | "prores_aw" | "prores_ks" => {
            if forge_alpha {
                "yuva444p10le"
            } else {
                "yuv422p10le"
            }
        }
        "liboapv" => match (forge_alpha, forge_twelve_bit) {
            (true, true) => "yuva444p12le",
            (true, false) => "yuva444p10le",
            (false, true) => "yuv422p12le",
            (false, false) => "yuv422p10le",
        },
        "libwebp" | "libwebp_anim" => {
            if forge_alpha {
                "yuva420p"
            } else {
                "yuv420p"
            }
        }
        _ => "",
    };

    String::from(forge_pixel)
}
