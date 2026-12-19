use crate::outfitter::contract::GrammarianDescription;

use super::grammarian_setting::{
    GrammarianRow, grammarian_description_build, grammarian_plain_create,
};

const GRAMMARIAN_CONSTANT_ARGUMENT: &str =
    "-minrate {quality} -maxrate {quality} -bufsize {quality}";

const GRAMMARIAN_OPEN_ROWS: &[GrammarianRow] = &[
    grammarian_bitrate_create(
        "Quality mode (bitrate targeted)",
        "-b:v 8M",
        "-rc_mode quality",
    ),
    grammarian_bitrate_create("Bitrate mode", "-b:v 8M", "-rc_mode bitrate"),
    grammarian_bitrate_create("Buffer mode", "-b:v 8M", "-rc_mode buffer"),
    grammarian_bitrate_create("Timestamp mode", "-b:v 8M", "-rc_mode timestamp"),
    grammarian_plain_create("Rate control off", "-rc_mode off"),
];

const GRAMMARIAN_QUICK_ROWS: &[GrammarianRow] = &[
    (
        "ICQ (constant quality)",
        "-global_quality",
        23.0,
        1.0,
        51.0,
        "",
    ),
    (
        "LA-ICQ (lookahead quality)",
        "-global_quality",
        23.0,
        1.0,
        51.0,
        "-look_ahead 1",
    ),
    ("CQP (constant quantizer)", "-q:v", 23.0, 0.0, 51.0, ""),
    grammarian_bitrate_create("VBR (target bitrate)", "-b:v 8M", ""),
    grammarian_bitrate_create("CBR", "-b:v 8M", "-maxrate {quality}"),
];

const GRAMMARIAN_DISCRETE_ROWS: &[GrammarianRow] = &[
    (
        "Constant quality (VBR + CQ)",
        "-cq",
        23.0,
        0.0,
        51.0,
        "-rc vbr -b:v 0",
    ),
    (
        "CQP (constant quantizer)",
        "-qp",
        23.0,
        0.0,
        51.0,
        "-rc constqp",
    ),
    grammarian_bitrate_create("VBR (target bitrate)", "-b:v 8M", "-rc vbr"),
    grammarian_bitrate_create("CBR", "-b:v 8M", "-rc cbr"),
    grammarian_plain_create("Lossless", "-tune lossless"),
];

const GRAMMARIAN_MEDIA_ROWS: &[GrammarianRow] = &[
    (
        "Quality",
        "-quality",
        75.0,
        0.0,
        100.0,
        "-rate_control quality",
    ),
    grammarian_bitrate_create("CBR", "-b:v 8M", "-rate_control cbr"),
    grammarian_bitrate_create("Peak-constrained VBR", "-b:v 8M", "-rate_control pc_vbr"),
    grammarian_bitrate_create("Unconstrained VBR", "-b:v 8M", "-rate_control u_vbr"),
    grammarian_bitrate_create("Low-delay VBR", "-b:v 8M", "-rate_control ld_vbr"),
    grammarian_bitrate_create("Global VBR", "-b:v 8M", "-rate_control g_vbr"),
    grammarian_bitrate_create("Global low-delay VBR", "-b:v 8M", "-rate_control gld_vbr"),
    grammarian_plain_create("Encoder default", "-rate_control default"),
];

const GRAMMARIAN_MODERN_ROWS: &[GrammarianRow] = &[
    ("Constant quality (CQ)", "-crf", 32.0, 0.0, 63.0, "-b:v 0"),
    ("Constrained quality", "-crf", 32.0, 0.0, 63.0, "-b:v 4M"),
    grammarian_bitrate_create("Target bitrate", "-b:v 4M", ""),
    grammarian_bitrate_create("Two-pass bitrate", "-b:v 4M", ""),
    grammarian_plain_create("Lossless", "-aom-params lossless=1"),
];

const GRAMMARIAN_SCALABLE_ROWS: &[GrammarianRow] = &[
    ("CRF (constant rate factor)", "-crf", 35.0, 0.0, 63.0, ""),
    ("CQP (constant quantizer)", "-qp", 35.0, 0.0, 63.0, ""),
    grammarian_bitrate_create("Target bitrate", "-b:v 4M", ""),
    grammarian_bitrate_create("CBR", "-b:v 4M", "-svtav1-params rc=2"),
];

pub(super) fn grammarian_codec_read(grammarian_kiln: &str) -> GrammarianDescription {
    match grammarian_kiln.trim().to_ascii_lowercase().as_str() {
        "libx264" => grammarian_standard_create(23.0, "-crf 0"),
        "libx265" => grammarian_standard_create(28.0, "-x265-params lossless=1"),
        "libopenh264" => grammarian_description_build(None, GRAMMARIAN_OPEN_ROWS),
        "libvvenc" => grammarian_pair_create(
            Some("-preset"),
            ("Constant QP", "-qp", 32.0, 0.0, 63.0, ""),
            "-b:v 8M",
        ),
        "libvpx" => grammarian_constrained_create(10.0, false),
        "libvpx-vp9" => grammarian_constrained_create(31.0, true),
        "libaom-av1" => grammarian_description_build(Some("-cpu-used"), GRAMMARIAN_MODERN_ROWS),
        "libsvtav1" => grammarian_description_build(Some("-preset"), GRAMMARIAN_SCALABLE_ROWS),
        "librav1e" => grammarian_pair_create(
            Some("-speed"),
            ("Constant quantizer", "-qp", 100.0, 0.0, 255.0, ""),
            "-b:v 4M",
        ),
        "libtheora" => grammarian_pair_create(
            Some("-speed_level"),
            ("Constant quality (qscale)", "-q:v", 7.0, 0.0, 10.0, ""),
            "-b:v 2M",
        ),
        "libxeve" => grammarian_description_build(
            Some("-preset"),
            &[
                ("CQP (constant quantizer)", "-qp", 32.0, 0.0, 51.0, ""),
                ("CRF (constant rate factor)", "-crf", 32.0, 10.0, 49.0, ""),
                grammarian_bitrate_create("ABR (target bitrate)", "-b:v 4M", ""),
            ],
        ),
        "libxavs2" => grammarian_pair_create(
            Some("-speed_level"),
            ("Constant QP", "-qp", 34.0, 1.0, 63.0, ""),
            "-b:v 4M",
        ),
        "liboapv" => grammarian_pair_create(
            Some("-preset"),
            ("CQP (constant quantizer)", "-qp", 32.0, 0.0, 63.0, ""),
            "-b:v 50M",
        ),
        "prores" | "prores_aw" => grammarian_linear_create(11.0, 1.0, 32.0),
        "prores_ks" => grammarian_description_build(
            None,
            &[
                ("Constant quantizer (qscale)", "-q:v", 11.0, 1.0, 32.0, ""),
                (
                    "Bits per macroblock",
                    "-bits_per_mb",
                    8000.0,
                    0.0,
                    8192.0,
                    "",
                ),
                grammarian_bitrate_create("Target bitrate", "-b:v 50M", ""),
            ],
        ),
        "ffv1" => grammarian_description_build(
            None,
            &[grammarian_plain_create("Lossless (only mode)", "")],
        ),
        "mjpeg" => grammarian_linear_create(5.0, 2.0, 31.0),
        "jpeg2000" => grammarian_description_build(
            None,
            &[
                ("Lossy (qscale)", "-q:v", 7.0, 1.0, 31.0, ""),
                grammarian_plain_create("Lossless (reversible DWT)", "-pred dwt53"),
            ],
        ),
        "libopenjpeg" => grammarian_description_build(
            None,
            &[
                grammarian_plain_create("Lossless (reversible)", ""),
                (
                    "Lossy (irreversible DWT)",
                    "-q:v",
                    7.0,
                    1.0,
                    31.0,
                    "-irreversible 1",
                ),
            ],
        ),
        "libwebp" | "libwebp_anim" => grammarian_description_build(
            None,
            &[
                ("Lossy quality", "-quality", 75.0, 0.0, 100.0, ""),
                grammarian_plain_create("Lossless", "-lossless 1"),
            ],
        ),
        "h264_qsv" | "hevc_qsv" | "av1_qsv" | "vp9_qsv" => {
            grammarian_description_build(Some("-preset"), GRAMMARIAN_QUICK_ROWS)
        }
        "h264_nvenc" | "hevc_nvenc" | "av1_nvenc" => {
            grammarian_description_build(Some("-preset"), GRAMMARIAN_DISCRETE_ROWS)
        }
        "h264_amf" | "hevc_amf" => grammarian_advanced_create(51.0),
        "av1_amf" => grammarian_advanced_create(255.0),
        "h264_mf" | "hevc_mf" => grammarian_description_build(None, GRAMMARIAN_MEDIA_ROWS),
        _ => grammarian_linear_create(5.0, 1.0, 31.0),
    }
}

const fn grammarian_bitrate_create(
    grammarian_token: &'static str,
    grammarian_option: &'static str,
    grammarian_argument: &'static str,
) -> GrammarianRow {
    (
        grammarian_token,
        grammarian_option,
        0.0,
        100.0,
        100_000.0,
        grammarian_argument,
    )
}

fn grammarian_pair_create(
    grammarian_speed: Option<&str>,
    grammarian_row: GrammarianRow,
    grammarian_bitrate: &'static str,
) -> GrammarianDescription {
    grammarian_description_build(
        grammarian_speed,
        &[
            grammarian_row,
            grammarian_bitrate_create("Target bitrate", grammarian_bitrate, ""),
        ],
    )
}

fn grammarian_standard_create(
    grammarian_default: f64,
    grammarian_pure_argument: &'static str,
) -> GrammarianDescription {
    grammarian_description_build(
        Some("-preset"),
        &[
            (
                "CRF (constant quality)",
                "-crf",
                grammarian_default,
                0.0,
                51.0,
                "",
            ),
            (
                "CQP (constant quantizer)",
                "-qp",
                grammarian_default,
                0.0,
                51.0,
                "",
            ),
            grammarian_bitrate_create("Target bitrate (ABR)", "-b:v 8M", ""),
            grammarian_bitrate_create("Two-pass bitrate", "-b:v 8M", ""),
            grammarian_bitrate_create("CBR", "-b:v 8M", GRAMMARIAN_CONSTANT_ARGUMENT),
            grammarian_plain_create("Lossless", grammarian_pure_argument),
        ],
    )
}

fn grammarian_constrained_create(
    grammarian_default: f64,
    grammarian_pure_flag: bool,
) -> GrammarianDescription {
    let grammarian_rows = [
        (
            "Constant quality (CQ)",
            "-crf",
            grammarian_default,
            0.0,
            63.0,
            "-b:v 0",
        ),
        (
            "Constrained quality",
            "-crf",
            grammarian_default,
            0.0,
            63.0,
            "-b:v 2M",
        ),
        grammarian_bitrate_create("Target bitrate", "-b:v 2M", ""),
        grammarian_bitrate_create("CBR", "-b:v 2M", GRAMMARIAN_CONSTANT_ARGUMENT),
        grammarian_plain_create("Lossless", "-lossless 1"),
    ];
    let grammarian_count = if grammarian_pure_flag { 5 } else { 4 };
    grammarian_description_build(
        Some("-cpu-used"),
        grammarian_rows
            .get(..grammarian_count)
            .unwrap_or(&grammarian_rows),
    )
}

fn grammarian_advanced_create(grammarian_maximum: f64) -> GrammarianDescription {
    grammarian_description_build(
        Some("-quality"),
        &[
            (
                "CQP (constant quantizer)",
                "-qp_i",
                22.0,
                0.0,
                grammarian_maximum,
                "-rc cqp",
            ),
            (
                "QVBR (quality VBR)",
                "-qvbr_quality_level",
                23.0,
                0.0,
                51.0,
                "-rc qvbr",
            ),
            grammarian_bitrate_create("Peak-constrained VBR", "-b:v 8M", "-rc vbr_peak"),
            grammarian_bitrate_create("Latency-constrained VBR", "-b:v 8M", "-rc vbr_latency"),
            grammarian_bitrate_create("CBR", "-b:v 8M", "-rc cbr"),
            grammarian_bitrate_create("High-quality VBR", "-b:v 8M", "-rc hqvbr"),
            grammarian_bitrate_create("High-quality CBR", "-b:v 8M", "-rc hqcbr"),
        ],
    )
}

fn grammarian_linear_create(
    grammarian_default: f64,
    grammarian_minimum: f64,
    grammarian_maximum: f64,
) -> GrammarianDescription {
    grammarian_pair_create(
        None,
        (
            "Constant quantizer (qscale)",
            "-q:v",
            grammarian_default,
            grammarian_minimum,
            grammarian_maximum,
            "",
        ),
        "-b:v 4M",
    )
}
