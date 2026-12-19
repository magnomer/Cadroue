use alloc::{format, string::String, vec::Vec};

use cadroue_domain::forge::contract::job_process::{
    JobProcessAdjustment, JobProcessPicture, JobProcessSetting, JobProcessTone, JobProcessTurn,
    JobProcessVideo,
};
use cadroue_domain::waybill::contract::{ColoristBalanceMethod, ColoristPoint};

use super::recipe::{forge_number_format, forge_option_append, forge_words_append};
use super::sound::forge_value_format;

pub(super) fn forge_video_append(
    job_arguments: &mut Vec<String>,
    job_video: &JobProcessVideo,
) -> bool {
    match job_video {
        JobProcessVideo::JobVideoExclusion => {
            job_arguments.push(String::from("-vn"));
            false
        }
        JobProcessVideo::JobVideoCopying => {
            forge_words_append(
                job_arguments,
                &["-c:v", "copy", "-avoid_negative_ts", "make_zero"],
            );
            false
        }
        JobProcessVideo::JobVideoEncoding(job_picture) => {
            forge_picture_write(job_arguments, job_picture, true)
        }
    }
}

pub(super) fn forge_picture_write(
    job_arguments: &mut Vec<String>,
    job_picture: &JobProcessPicture,
    job_filter_flag: bool,
) -> bool {
    if !job_picture.job_picture_encoder.is_empty() {
        forge_words_append(job_arguments, &["-c:v", &job_picture.job_picture_encoder]);
        let job_value = forge_value_format(&job_picture.job_picture_value);
        if let Some(job_option) = &job_picture.job_picture_option
            && !job_value.is_empty()
        {
            forge_words_append(job_arguments, &[job_option, &job_value]);
        }
        for job_part in job_picture.job_picture_argument.split_whitespace() {
            job_arguments.push(job_part.replace("{quality}", &job_value));
        }
        if job_picture.job_picture_pass > 0 {
            let job_pass = format!("{}", job_picture.job_picture_pass);
            forge_words_append(
                job_arguments,
                &[
                    "-pass",
                    &job_pass,
                    "-passlogfile",
                    &job_picture.job_picture_journal,
                ],
            );
        }
        for job_setting in job_picture
            .job_picture_speed
            .iter()
            .chain(job_picture.job_picture_extras.iter())
        {
            forge_setting_append(job_arguments, job_setting);
        }
    }

    if job_filter_flag {
        if !job_picture.job_picture_adjustments.is_empty() {
            let job_adjustment = forge_adjustment_write(&job_picture.job_picture_adjustments);
            forge_words_append(job_arguments, &["-vf", &job_adjustment]);
        }
        forge_option_append(job_arguments, "-r", job_picture.job_picture_rate.as_deref());
        forge_option_append(
            job_arguments,
            "-pix_fmt",
            job_picture.job_picture_pixel.as_deref(),
        );
    }

    if job_picture.job_picture_pass != 1 {
        return false;
    }
    forge_words_append(job_arguments, &["-an", "-f", "null", "-"]);
    true
}

pub(super) fn forge_adjustment_write(job_adjustments: &[JobProcessAdjustment]) -> String {
    job_adjustments
        .iter()
        .map(forge_adjustment_format)
        .collect::<Vec<_>>()
        .join(",")
}

fn forge_adjustment_format(job_adjustment: &JobProcessAdjustment) -> String {
    match job_adjustment {
        JobProcessAdjustment::JobMirrorAdjustment => String::from("hflip"),
        JobProcessAdjustment::JobInversionAdjustment => String::from("vflip"),
        JobProcessAdjustment::JobTurnAdjustment(JobProcessTurn::JobClockwiseTurn) => {
            String::from("transpose=1")
        }
        JobProcessAdjustment::JobTurnAdjustment(JobProcessTurn::JobCounterclockwiseTurn) => {
            String::from("transpose=2")
        }
        JobProcessAdjustment::JobCropAdjustment(job_edges) => format!(
            "crop=max(2\\,trunc((in_w-{}-{})/2)*2):max(2\\,trunc((in_h-{}-{})/2)*2):{}:{}",
            job_edges.framer_left_edge,
            job_edges.framer_right_edge,
            job_edges.framer_top_edge,
            job_edges.framer_bottom_edge,
            job_edges.framer_left_edge,
            job_edges.framer_top_edge
        ),
        JobProcessAdjustment::JobToneAdjustment(job_tones) => format!(
            "eq={}",
            job_tones
                .iter()
                .map(forge_tone_format)
                .collect::<Vec<_>>()
                .join(":")
        ),
        JobProcessAdjustment::JobBalanceAdjustment {
            job_balance_method,
            job_balance_saturation,
        } => {
            let job_method = match job_balance_method {
                ColoristBalanceMethod::ColoristMethodAverage => "average",
                ColoristBalanceMethod::ColoristMethodExtremum => "minmax",
                _ => "median",
            };
            format!(
                "colorcorrect=analyze={job_method}:saturation={}",
                forge_number_format(*job_balance_saturation)
            )
        }
        JobProcessAdjustment::JobMixerAdjustment {
            job_mixer_red,
            job_mixer_green,
            job_mixer_blue,
        } => format!(
            "colorchannelmixer=rr={}:gg={}:bb={}",
            forge_number_format(*job_mixer_red),
            forge_number_format(*job_mixer_green),
            forge_number_format(*job_mixer_blue)
        ),
        JobProcessAdjustment::JobExposureAdjustment(job_exposure) => {
            format!("exposure=exposure={}", forge_number_format(*job_exposure))
        }
        JobProcessAdjustment::JobCurveAdjustment {
            job_curve_master,
            job_curve_red,
            job_curve_green,
            job_curve_blue,
        } => forge_curve_format(&[
            ("master", job_curve_master),
            ("red", job_curve_red),
            ("green", job_curve_green),
            ("blue", job_curve_blue),
        ]),
        JobProcessAdjustment::JobScaleAdjustment {
            job_scale_width,
            job_scale_height,
            job_scale_reaction,
            job_scale_range,
        } => forge_scale_format(
            *job_scale_width,
            *job_scale_height,
            *job_scale_reaction,
            *job_scale_range,
        ),
        JobProcessAdjustment::JobRatioAdjustment => String::from("setsar=1"),
        JobProcessAdjustment::JobRangeAdjustment(job_fullness) => {
            format!("scale={}", forge_range_write(*job_fullness))
        }
        JobProcessAdjustment::JobFormatAdjustment(job_pixel) => format!("format={job_pixel}"),
    }
}

fn forge_tone_format(job_tone: &JobProcessTone) -> String {
    let (job_name, job_value) = match job_tone {
        JobProcessTone::JobToneBrightness(job_value) => ("brightness", job_value),
        JobProcessTone::JobToneContrast(job_value) => ("contrast", job_value),
        JobProcessTone::JobToneSaturation(job_value) => ("saturation", job_value),
        JobProcessTone::JobToneGamma(job_value) => ("gamma", job_value),
        JobProcessTone::JobToneRed(job_value) => ("gamma_r", job_value),
        JobProcessTone::JobToneGreen(job_value) => ("gamma_g", job_value),
        JobProcessTone::JobToneBlue(job_value) => ("gamma_b", job_value),
        JobProcessTone::JobToneWeight(job_value) => ("gamma_weight", job_value),
    };
    format!("{job_name}={}", forge_number_format(*job_value))
}

fn forge_curve_format(job_channels: &[(&str, &Option<Vec<ColoristPoint>>)]) -> String {
    let mut job_parts = Vec::new();
    for (job_name, job_points) in job_channels {
        let Some(job_points) = job_points else {
            continue;
        };
        let job_points = job_points
            .iter()
            .map(|job_point| {
                format!(
                    "{}/{}",
                    forge_number_format(job_point.colorist_point_input),
                    forge_number_format(job_point.colorist_point_output)
                )
            })
            .collect::<Vec<_>>()
            .join(" ");
        job_parts.push(format!("{job_name}='{job_points}'"));
    }
    job_parts.push(String::from("interp=pchip"));
    format!("curves={}", job_parts.join(":"))
}

fn forge_scale_format(
    job_width: i64,
    job_height: i64,
    job_reaction: bool,
    job_range: Option<bool>,
) -> String {
    let job_suffix = job_range
        .map(|job_fullness| format!(":{}", forge_range_write(job_fullness)))
        .unwrap_or_default();
    let job_short_edge = job_width.min(job_height);
    let job_long_edge = job_width.max(job_height);
    if !job_reaction || job_short_edge == job_long_edge {
        return format!("scale={job_width}:{job_height}{job_suffix}");
    }

    let job_span = job_long_edge - job_short_edge;
    format!(
        "scale=w={job_short_edge}+{job_span}*gte(iw\\,ih):\
         h={job_long_edge}-{job_span}*gte(iw\\,ih){job_suffix}"
    )
}

fn forge_range_write(job_fullness: bool) -> &'static str {
    if job_fullness {
        "in_range=full:out_range=pc"
    } else {
        "in_range=full:out_range=tv"
    }
}

fn forge_setting_append(job_arguments: &mut Vec<String>, job_setting: &JobProcessSetting) {
    job_arguments.push(job_setting.job_setting_option.clone());
    job_arguments.push(forge_value_format(&job_setting.job_setting_value));
}
