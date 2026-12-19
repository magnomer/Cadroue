use alloc::{format, string::String, vec::Vec};

use cadroue_domain::surveyor::contract::{WatchmanLuminanceMode, WatchmanMetricMode, WatchmanPass};

const WATCHMAN_LUMINANCE_SCALE: &str = "scale=-2:108,";
const WATCHMAN_ACCELERATION_SCALE: &str = "scale=-2:54,";
const WATCHMAN_LUMINANCE_EXPRESSION: &str =
    "format=yuv420p,signalstats,metadata=print:key=lavfi.signalstats.YAVG";
const WATCHMAN_FADE_EXPRESSION: &str =
    "scale=-2:54,format=yuv420p,signalstats,metadata=print:key=lavfi.signalstats.YHIGH";

pub(super) fn watchman_arguments_build(
    watchman_pass: &WatchmanPass,
    watchman_path: &str,
) -> Vec<String> {
    let mut watchman_audio = false;
    let watchman_filter_expression = match *watchman_pass {
        WatchmanPass::WatchmanPassBlankness {
            watchman_pass_minimum,
            watchman_pass_coverage,
            watchman_pass_tolerance,
            watchman_pass_matte,
        } => {
            let watchman_minimum = watchman_number_format(watchman_pass_minimum);
            let watchman_coverage = watchman_number_format(watchman_pass_coverage);
            let watchman_tolerance = if watchman_pass_tolerance.is_finite() {
                watchman_pass_tolerance.clamp(0.0, 1.0)
            } else {
                0.0
            };
            let (watchman_prefix, watchman_pixel) = match watchman_pass_matte {
                Some([watchman_red, watchman_green, watchman_blue]) => {
                    let watchman_limit = watchman_tolerance * 255.0;
                    let watchman_integer = watchman_limit as u8;
                    let watchman_fraction = watchman_limit - f64::from(watchman_integer);
                    let watchman_threshold = watchman_integer.saturating_add(u8::from(
                        watchman_fraction > 0.5
                            || (watchman_fraction == 0.5 && watchman_integer % 2 != 0),
                    ));
                    let watchman_expression = format!(
                        "lte(abs(r(X,Y)-{watchman_red}),{watchman_threshold})*\
                         lte(abs(g(X,Y)-{watchman_green}),{watchman_threshold})*\
                         lte(abs(b(X,Y)-{watchman_blue}),{watchman_threshold})"
                    );
                    let watchman_expression = format!("if({watchman_expression},0,255)");
                    (
                        format!(
                            "format=gbrp,geq=r='{watchman_expression}':g='{watchman_expression}':\
                             b='{watchman_expression}',format=gray,"
                        ),
                        String::from("0.1"),
                    )
                }
                None => (String::new(), watchman_number_format(watchman_tolerance)),
            };
            format!(
                "{watchman_prefix}blackdetect=d={watchman_minimum}:pic_th={watchman_coverage}:\
                 pix_th={watchman_pixel}"
            )
        }
        WatchmanPass::WatchmanPassScene {
            watchman_pass_threshold,
        } => format!(
            "scdet=threshold={},metadata=print:key=lavfi.scd.time",
            watchman_number_format(watchman_pass_threshold)
        ),
        WatchmanPass::WatchmanPassStillness {
            watchman_pass_tolerance,
            watchman_pass_minimum,
        } => format!(
            "freezedetect=n={}:d={}",
            watchman_number_format(watchman_pass_tolerance * 0.01),
            watchman_number_format(watchman_pass_minimum)
        ),
        WatchmanPass::WatchmanPassLuminance { watchman_pass_mode } => {
            let watchman_scale = match watchman_pass_mode {
                WatchmanLuminanceMode::WatchmanLuminanceCompleteness => "",
                WatchmanLuminanceMode::WatchmanLuminanceStandard => WATCHMAN_LUMINANCE_SCALE,
                WatchmanLuminanceMode::WatchmanLuminanceAcceleration => WATCHMAN_ACCELERATION_SCALE,
            };
            format!("{watchman_scale}{WATCHMAN_LUMINANCE_EXPRESSION}")
        }
        WatchmanPass::WatchmanPassSilence {
            watchman_pass_threshold,
            watchman_pass_minimum,
        } => {
            watchman_audio = true;
            format!(
                "silencedetect=noise={}dB:d={}",
                watchman_number_format(watchman_pass_threshold),
                watchman_number_format(watchman_pass_minimum)
            )
        }
        WatchmanPass::WatchmanPassVolume {
            watchman_pass_metric,
        } => {
            watchman_audio = true;
            String::from(match watchman_pass_metric {
                WatchmanMetricMode::WatchmanMetricLufs => {
                    "ebur128=metadata=1,ametadata=print:key=lavfi.r128.M"
                }
                WatchmanMetricMode::WatchmanMetricRms => {
                    "astats=metadata=1:reset=1,ametadata=print:key=lavfi.astats.Overall.RMS_level"
                }
            })
        }
        WatchmanPass::WatchmanPassFade => String::from(WATCHMAN_FADE_EXPRESSION),
    };

    let mut watchman_arguments = Vec::with_capacity(19);
    watchman_arguments.extend(
        [
            "-hide_banner",
            "-nostdin",
            "-nostats",
            "-progress",
            "pipe:1",
        ]
        .into_iter()
        .map(String::from),
    );
    if matches!(
        watchman_pass,
        WatchmanPass::WatchmanPassLuminance {
            watchman_pass_mode: WatchmanLuminanceMode::WatchmanLuminanceAcceleration,
        }
    ) {
        watchman_arguments.extend(["-skip_frame", "noref"].into_iter().map(String::from));
    }
    let (watchman_map, watchman_option, watchman_exclusion) = if watchman_audio {
        ("0:a:0", "-af", "-vn")
    } else {
        ("0:v:0", "-vf", "-an")
    };
    let watchman_source = format!("file:{watchman_path}");
    watchman_arguments.extend(
        [
            "-protocol_whitelist",
            "file",
            "-i",
            &watchman_source,
            "-map",
            watchman_map,
            watchman_option,
            &watchman_filter_expression,
            watchman_exclusion,
            "-f",
            "null",
            "-",
        ]
        .into_iter()
        .map(String::from),
    );
    watchman_arguments
}

fn watchman_number_format(watchman_value: f64) -> String {
    let mut watchman_number = format!("{watchman_value:.5}");
    let watchman_number_length = watchman_number
        .trim_end_matches('0')
        .trim_end_matches('.')
        .len();
    watchman_number.truncate(watchman_number_length);
    if watchman_number.is_empty() || watchman_number == "-" {
        watchman_number.clear();
        watchman_number.push('0');
    }
    watchman_number
}
