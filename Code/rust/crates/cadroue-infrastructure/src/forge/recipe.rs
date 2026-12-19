use super::picture::{forge_adjustment_write, forge_picture_write, forge_video_append};
use super::repair::{forge_repair_append, forge_salvage_append, forge_verification_write};
use super::sound::{
    forge_audio_append, forge_chain_write, forge_maps_append, forge_multiplexing_append,
    forge_sound_write, forge_tracks_append,
};
use alloc::{format, string::String, vec::Vec};
use cadroue_domain::forge::contract::job_process::{
    JobProcessAdjustment, JobProcessCombination, JobProcessEntirety, JobProcessGraph,
    JobProcessOpening, JobProcessRecipe, JobProcessVideo,
};
use core::fmt::Write as _;

const FORGE_STATS_PERIOD: &str = "0.5";
const FORGE_SAMPLE_ENCODER: &str = "pcm_s32le";
const FORGE_DEFAULT_RATE: i32 = 48_000;

pub(super) fn forge_list_write(job_parts: &[String]) -> String {
    let mut job_output = String::new();
    for job_part in job_parts {
        let job_path = match job_part.strip_prefix("\\\\?\\") {
            Some(job_rest)
                if job_rest
                    .get(..4)
                    .is_some_and(|job_head| job_head.eq_ignore_ascii_case("UNC\\")) =>
            {
                format!("\\\\{}", job_rest.get(4..).unwrap_or_default())
            }
            Some(job_rest) => String::from(job_rest),
            None => String::from(job_part),
        };
        let job_part_word = job_path.replace('\\', "/").replace('\'', "'\\''");
        let _ = writeln!(job_output, "file '{job_part_word}'");
    }
    job_output
}

pub(super) fn forge_recipe_write(job_recipe: &JobProcessRecipe) -> Vec<String> {
    use JobProcessRecipe::{JobAnalysisRecipe, JobCombinationRecipe, JobEntiretyRecipe};
    use JobProcessRecipe::{JobExtractRecipe, JobRepairRecipe, JobSalvageRecipe};
    use JobProcessRecipe::{JobTreatmentRecipe, JobVerificationRecipe};
    let mut job_arguments = Vec::new();
    if let JobVerificationRecipe { job_recipe_input } = job_recipe {
        return forge_verification_write(job_recipe_input);
    }
    forge_words_append(
        &mut job_arguments,
        &[
            "-hide_banner",
            "-nostdin",
            "-y",
            "-progress",
            "pipe:1",
            "-nostats",
            "-stats_period",
            FORGE_STATS_PERIOD,
        ],
    );
    match job_recipe {
        JobVerificationRecipe { .. } => {}
        JobSalvageRecipe(job_salvage) => forge_salvage_append(&mut job_arguments, job_salvage),
        JobRepairRecipe(job_repair) => forge_repair_append(&mut job_arguments, job_repair),
        JobEntiretyRecipe(job_entirety) => forge_entirety_append(&mut job_arguments, job_entirety),
        JobCombinationRecipe(job_combination) => {
            forge_combination_append(&mut job_arguments, job_combination);
        }
        JobExtractRecipe {
            job_recipe_source,
            job_recipe_origin,
            job_recipe_span,
            job_recipe_output,
        } => {
            forge_seek_append(&mut job_arguments, *job_recipe_origin);
            forge_words_append(
                &mut job_arguments,
                &["-i", job_recipe_source, "-map", "0:a:0"],
            );
            if *job_recipe_origin > 0 {
                forge_words_append(&mut job_arguments, &["-ss", "0"]);
            }
            forge_words_append(&mut job_arguments, &["-vn", "-c:a", FORGE_SAMPLE_ENCODER]);
            forge_span_append(&mut job_arguments, *job_recipe_span);
            job_arguments.push(job_recipe_output.clone());
        }
        JobAnalysisRecipe {
            job_recipe_input,
            job_recipe_chain,
        } => {
            let job_chain = forge_chain_write(job_recipe_chain);
            forge_words_append(
                &mut job_arguments,
                &["-i", job_recipe_input, "-af", &job_chain, "-f", "null", "-"],
            );
        }
        JobTreatmentRecipe {
            job_recipe_input,
            job_recipe_chain,
            job_recipe_rate,
            job_recipe_output,
        } => {
            let job_chain = forge_chain_write(job_recipe_chain);
            let job_rate = if *job_recipe_rate > 0 {
                *job_recipe_rate
            } else {
                FORGE_DEFAULT_RATE
            };
            forge_words_append(
                &mut job_arguments,
                &[
                    "-i",
                    job_recipe_input,
                    "-af",
                    &job_chain,
                    "-c:a",
                    FORGE_SAMPLE_ENCODER,
                    "-ar",
                    &format!("{job_rate}"),
                ],
            );
            job_arguments.push(job_recipe_output.clone());
        }
    }
    job_arguments
}

fn forge_entirety_append(job_arguments: &mut Vec<String>, job_entirety: &JobProcessEntirety) {
    let job_video = &job_entirety.job_entirety_video;
    let job_pass_flag = matches!(
        job_video,
        JobProcessVideo::JobVideoEncoding(job_picture) if job_picture.job_picture_pass == 1
    );
    let job_video_flag = !matches!(job_video, JobProcessVideo::JobVideoExclusion);
    let job_tracks = job_entirety.job_entirety_tracks.as_deref();
    forge_seek_append(job_arguments, job_entirety.job_entirety_origin);
    forge_words_append(job_arguments, &["-i", &job_entirety.job_entirety_source]);
    if !job_pass_flag && let Some(job_treatment) = &job_entirety.job_entirety_treatment {
        forge_words_append(job_arguments, &["-i", job_treatment]);
    }
    if job_entirety.job_entirety_origin > 0 {
        match job_entirety.job_entirety_opening {
            JobProcessOpening::JobOpeningRetention => {}
            JobProcessOpening::JobOpeningBoundary => {
                forge_words_append(job_arguments, &["-copypriorss", "0"]);
            }
            JobProcessOpening::JobOpeningOrigin => {
                forge_words_append(job_arguments, &["-ss", "0"]);
            }
        }
    }
    if !job_pass_flag && job_entirety.job_entirety_treatment.is_some() {
        forge_maps_append(job_arguments, job_entirety, job_tracks, job_video_flag);
    }
    forge_span_append(job_arguments, job_entirety.job_entirety_span);
    if job_pass_flag && let Some(job_tracks) = job_tracks {
        forge_tracks_append(job_arguments, job_tracks, true);
    }
    if forge_video_append(job_arguments, job_video) {
        return;
    }
    if job_entirety.job_entirety_treatment.is_some() {
        forge_multiplexing_append(job_arguments, &job_entirety.job_entirety_audio);
    } else {
        forge_audio_append(
            job_arguments,
            &job_entirety.job_entirety_audio,
            job_video_flag,
            job_tracks,
        );
    }
    forge_muxer_append(job_arguments, &job_entirety.job_entirety_muxer);
    job_arguments.push(job_entirety.job_entirety_output.clone());
}

fn forge_combination_append(
    job_arguments: &mut Vec<String>,
    job_combination: &JobProcessCombination,
) {
    if let Some(job_graph) = &job_combination.job_combination_graph {
        forge_graph_append(job_arguments, job_combination, job_graph);
        return;
    }
    forge_words_append(
        job_arguments,
        &[
            "-f",
            "concat",
            "-safe",
            "0",
            "-i",
            &job_combination.job_combination_list,
        ],
    );
    if forge_video_append(job_arguments, &job_combination.job_combination_video) {
        return;
    }
    let job_video_flag = !matches!(
        job_combination.job_combination_video,
        JobProcessVideo::JobVideoExclusion
    );
    forge_audio_append(
        job_arguments,
        &job_combination.job_combination_audio,
        job_video_flag,
        None,
    );
    forge_muxer_append(job_arguments, &job_combination.job_combination_muxer);
    job_arguments.push(job_combination.job_combination_output.clone());
}

fn forge_graph_append(
    job_arguments: &mut Vec<String>,
    job_combination: &JobProcessCombination,
    job_graph: &JobProcessGraph,
) {
    for job_clip in &job_graph.job_graph_sources {
        forge_words_append(job_arguments, &["-i", &job_clip.job_clip_path]);
    }
    let job_adjustments: &[JobProcessAdjustment] = match &job_combination.job_combination_video {
        JobProcessVideo::JobVideoEncoding(job_picture) => &job_picture.job_picture_adjustments,
        _ => &[],
    };
    if job_graph.job_graph_video || !job_graph.job_graph_track.is_empty() {
        let job_graph_word = forge_graph_format(job_graph, job_adjustments);
        forge_words_append(job_arguments, &["-filter_complex", &job_graph_word]);
    }
    if job_graph.job_graph_video {
        forge_words_append(job_arguments, &["-map", "[vout]"]);
        let job_analysis_flag = match &job_combination.job_combination_video {
            JobProcessVideo::JobVideoEncoding(job_picture) => {
                forge_picture_write(job_arguments, job_picture, false)
            }
            _ => forge_video_append(job_arguments, &job_combination.job_combination_video),
        };
        if job_analysis_flag {
            return;
        }
    } else {
        job_arguments.push(String::from("-vn"));
        if let JobProcessVideo::JobVideoEncoding(job_picture) =
            &job_combination.job_combination_video
            && job_picture.job_picture_pass == 1
        {
            forge_words_append(job_arguments, &["-an", "-f", "null", "-"]);
            return;
        }
    }
    if !job_graph.job_graph_track.is_empty() {
        for job_track_index in 0..job_graph.job_graph_track.len() {
            let job_label = format!("[aout{job_track_index}]");
            forge_words_append(job_arguments, &["-map", &job_label]);
        }
        forge_sound_write(job_arguments, &job_combination.job_combination_audio);
    } else {
        job_arguments.push(String::from("-an"));
    }
    forge_muxer_append(job_arguments, &job_combination.job_combination_muxer);
    job_arguments.push(job_combination.job_combination_output.clone());
}

fn forge_graph_format(
    job_graph: &JobProcessGraph,
    job_adjustments: &[JobProcessAdjustment],
) -> String {
    let mut job_segments: Vec<String> = Vec::new();
    let mut job_join_inputs = String::new();
    let job_width = job_graph.job_graph_width;
    let job_height = job_graph.job_graph_height;
    let job_pixel = &job_graph.job_graph_pixel;
    let (job_fps_clause, job_fps_color) = job_graph
        .job_graph_rate
        .as_deref()
        .map(|job_rate| (format!(",fps={job_rate}"), format!(":r={job_rate}")))
        .unwrap_or_default();

    for (job_index, job_clip) in job_graph.job_graph_sources.iter().enumerate() {
        let job_duration = forge_decimal_format(job_clip.job_clip_duration, 6);
        if job_graph.job_graph_video {
            if job_clip.job_clip_video {
                job_segments.push(format!(
                    "[{job_index}:v:0]scale={job_width}:{job_height}:\
                     force_original_aspect_ratio=decrease,\
                     pad={job_width}:{job_height}:(ow-iw)/2:(oh-ih)/2,\
                     setsar=1{job_fps_clause},format={job_pixel},\
                     setpts=PTS-STARTPTS[v{job_index}]"
                ));
            } else {
                job_segments.push(format!(
                    "color=c=black:s={job_width}x{job_height}{job_fps_color}:d={job_duration},\
                     setsar=1,format={job_pixel},setpts=PTS-STARTPTS[v{job_index}]"
                ));
            }
            let _ = write!(job_join_inputs, "[v{job_index}]");
        }
        for (job_track_index, job_track) in job_graph.job_graph_track.iter().enumerate() {
            let job_sample = job_track.job_track_sample;
            let job_layout = &job_track.job_track_layout;
            if job_track_index < job_clip.job_clip_track {
                job_segments.push(format!(
                    "[{job_index}:a:{job_track_index}]aresample={job_sample},\
                     aformat=sample_fmts=fltp:channel_layouts={job_layout},\
                     asetpts=PTS-STARTPTS[a{job_index}_{job_track_index}]"
                ));
            } else {
                job_segments.push(format!(
                    "anullsrc=r={job_sample}:cl={job_layout},atrim=duration={job_duration},\
                     asetpts=PTS-STARTPTS[a{job_index}_{job_track_index}]"
                ));
            }
            let _ = write!(job_join_inputs, "[a{job_index}_{job_track_index}]");
        }
    }

    let job_video_count = usize::from(job_graph.job_graph_video);
    let job_audio_count = job_graph.job_graph_track.len();
    let job_count = job_graph.job_graph_sources.len();
    let job_has_adjustments = job_graph.job_graph_video && !job_adjustments.is_empty();
    let mut job_outputs = String::new();
    if job_graph.job_graph_video {
        job_outputs.push_str(if job_has_adjustments {
            "[vcat]"
        } else {
            "[vout]"
        });
    }
    for job_track_index in 0..job_audio_count {
        let _ = write!(job_outputs, "[aout{job_track_index}]");
    }
    job_segments.push(format!(
        "{job_join_inputs}concat=n={job_count}:\
         v={job_video_count}:a={job_audio_count}{job_outputs}"
    ));
    if job_has_adjustments {
        job_segments.push(format!(
            "[vcat]{}[vout]",
            forge_adjustment_write(job_adjustments)
        ));
    }
    job_segments.join(";")
}

fn forge_seek_append(job_arguments: &mut Vec<String>, job_origin: i64) {
    if job_origin > 0 {
        forge_words_append(job_arguments, &["-ss", &forge_time_format(job_origin)]);
    }
}

fn forge_span_append(job_arguments: &mut Vec<String>, job_span: i64) {
    if job_span > 0 {
        forge_words_append(job_arguments, &["-t", &forge_time_format(job_span)]);
    }
}

fn forge_muxer_append(job_arguments: &mut Vec<String>, job_muxer: &str) {
    if !job_muxer.is_empty() {
        forge_words_append(job_arguments, &["-f", job_muxer]);
    }
}

pub(super) fn forge_option_append(
    job_arguments: &mut Vec<String>,
    job_flag: &str,
    job_value: Option<&str>,
) {
    if let Some(job_value) = job_value {
        forge_words_append(job_arguments, &[job_flag, job_value]);
    }
}

pub(super) fn forge_words_append(job_arguments: &mut Vec<String>, job_words: &[&str]) {
    job_arguments.extend(job_words.iter().copied().map(String::from));
}

fn forge_time_format(job_ticks: i64) -> String {
    forge_decimal_format(job_ticks as f64 / 10_000_000.0, 7)
}

pub(super) fn forge_number_format(job_value: f64) -> String {
    forge_decimal_format(job_value, 3)
}

pub(super) fn forge_decimal_format(job_value: f64, job_places: usize) -> String {
    if !job_value.is_finite() {
        return String::from("0");
    }
    let job_output_value = format!("{job_value:.job_places$}");
    let job_output_value = job_output_value.trim_end_matches('0').trim_end_matches('.');
    String::from(if job_output_value.is_empty() || job_output_value == "-" {
        "0"
    } else {
        job_output_value
    })
}
