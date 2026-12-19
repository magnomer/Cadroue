use alloc::{string::String, vec::Vec};

use cadroue_domain::forge::contract::job_process::{JobProcessRepair, JobProcessSalvage};

use super::recipe::{forge_decimal_format, forge_option_append, forge_words_append};

pub(super) fn forge_verification_write(job_input: &str) -> Vec<String> {
    [
        "-hide_banner",
        "-nostdin",
        "-v",
        "error",
        "-xerror",
        "-i",
        job_input,
        "-f",
        "null",
        "-",
    ]
    .into_iter()
    .map(String::from)
    .collect()
}

pub(super) fn forge_repair_append(job_arguments: &mut Vec<String>, job_repair: &JobProcessRepair) {
    forge_option_append(
        job_arguments,
        "-err_detect",
        job_repair.job_repair_detection.as_deref(),
    );
    forge_option_append(
        job_arguments,
        "-fflags",
        job_repair.job_repair_flag.as_deref(),
    );
    forge_words_append(
        job_arguments,
        &[
            "-i",
            &job_repair.job_repair_input,
            "-map",
            "0",
            "-c",
            "copy",
        ],
    );
    if let Some(job_encoder) = &job_repair.job_repair_encoder {
        forge_words_append(
            job_arguments,
            &["-c:v", job_encoder, "-fps_mode", "passthrough"],
        );
    }
    forge_option_append(
        job_arguments,
        "-bsf:v",
        job_repair.job_repair_argument.as_deref(),
    );
    forge_option_append(job_arguments, "-f", job_repair.job_repair_muxer.as_deref());
    if job_repair.job_repair_header {
        forge_words_append(job_arguments, &["-movflags", "+faststart"]);
    }
    job_arguments.push(job_repair.job_repair_output.clone());
}

pub(super) fn forge_salvage_append(
    job_arguments: &mut Vec<String>,
    job_salvage: &JobProcessSalvage,
) {
    forge_words_append(job_arguments, &["-err_detect", "ignore_err"]);
    if job_salvage.job_salvage_origin.is_finite() && job_salvage.job_salvage_origin > 0.0 {
        let job_origin = forge_decimal_format(job_salvage.job_salvage_origin, 7);
        forge_words_append(job_arguments, &["-ss", &job_origin]);
    }
    forge_words_append(job_arguments, &["-i", &job_salvage.job_salvage_input]);
    if job_salvage.job_salvage_length.is_finite() && job_salvage.job_salvage_length > 0.0 {
        let job_length = forge_decimal_format(job_salvage.job_salvage_length, 7);
        forge_words_append(job_arguments, &["-t", &job_length]);
    }
    forge_words_append(
        job_arguments,
        &[
            "-map",
            "0",
            "-c",
            "copy",
            "-ignore_unknown",
            "-avoid_negative_ts",
            "make_zero",
            &job_salvage.job_salvage_output,
        ],
    );
}
