use alloc::{format, string::String, vec::Vec};
use core::fmt::Write as _;

use cadroue_domain::forge::contract::job_process::{
    JobProcessAudio, JobProcessChain, JobProcessChannel, JobProcessEntirety, JobProcessLoudness,
    JobProcessSound, JobProcessSuffix, JobProcessValue,
};
use cadroue_domain::waybill::contract::{
    AcousticianGrain, AcousticianLeveling, AcousticianOutput, AcousticianPassbandSetting,
    AcousticianStage, WaybillStream, WaybillTrack,
};

use super::recipe::{forge_number_format, forge_words_append};

const FORGE_SUMMARY_SUFFIX: &str = ":print_format=json";

pub(super) fn forge_audio_append(
    job_arguments: &mut Vec<String>,
    job_audio: &JobProcessAudio,
    job_video_flag: bool,
    job_tracks: Option<&[WaybillTrack]>,
) {
    if let Some(job_tracks) = job_tracks {
        forge_tracks_append(job_arguments, job_tracks, false);
    } else {
        if job_video_flag {
            forge_words_append(job_arguments, &["-map", "0:v:0?"]);
        }
        if !matches!(job_audio, JobProcessAudio::JobAudioExclusion) {
            forge_words_append(
                job_arguments,
                &[
                    "-map",
                    if forge_entirety_check(job_audio) {
                        "0:a?"
                    } else {
                        "0:a:0?"
                    },
                ],
            );
        }
    }
    forge_sound_write(job_arguments, job_audio);
}

pub(super) fn forge_tracks_append(
    job_arguments: &mut Vec<String>,
    job_tracks: &[WaybillTrack],
    job_pass_flag: bool,
) {
    for job_track in job_tracks {
        if !job_pass_flag || job_track.waybill_track_stream == WaybillStream::WaybillStreamVideo {
            forge_words_append(
                job_arguments,
                &["-map", &format!("0:{}", job_track.waybill_track_index)],
            );
        }
    }
}

pub(super) fn forge_maps_append(
    job_arguments: &mut Vec<String>,
    job_entirety: &JobProcessEntirety,
    job_tracks: Option<&[WaybillTrack]>,
    job_video_flag: bool,
) {
    if let Some(job_tracks) = job_tracks {
        forge_tracks_append(job_arguments, job_tracks, false);
    } else if job_video_flag {
        forge_words_append(job_arguments, &["-map", "0:v:0?"]);
    }
    forge_words_append(job_arguments, &["-map", "1:a:0"]);
    if job_tracks.is_none() && forge_entirety_check(&job_entirety.job_entirety_audio) {
        forge_words_append(job_arguments, &["-map", "0:a?", "-map", "-0:a:0?"]);
    }
}

fn forge_entirety_check(job_audio: &JobProcessAudio) -> bool {
    match job_audio {
        JobProcessAudio::JobAudioExclusion => false,
        JobProcessAudio::JobAudioCopying { job_audio_entirety } => *job_audio_entirety,
        JobProcessAudio::JobAudioEncoding(job_sound) => job_sound.job_sound_entirety,
    }
}

pub(super) fn forge_sound_write(job_arguments: &mut Vec<String>, job_audio: &JobProcessAudio) {
    match job_audio {
        JobProcessAudio::JobAudioExclusion => job_arguments.push(String::from("-an")),
        JobProcessAudio::JobAudioCopying { .. } => {
            forge_words_append(job_arguments, &["-c:a", "copy"]);
        }
        JobProcessAudio::JobAudioEncoding(job_sound) => {
            forge_sound_append(job_arguments, job_sound, "");
        }
    }
}

pub(super) fn forge_multiplexing_append(
    job_arguments: &mut Vec<String>,
    job_audio: &JobProcessAudio,
) {
    if let JobProcessAudio::JobAudioEncoding(job_sound) = job_audio
        && job_sound.job_sound_entirety
    {
        forge_words_append(job_arguments, &["-c:a", "copy"]);
        forge_sound_append(job_arguments, job_sound, ":0");
        return;
    }
    forge_sound_write(job_arguments, job_audio);
}

fn forge_sound_append(
    job_arguments: &mut Vec<String>,
    job_sound: &JobProcessSound,
    job_stream: &str,
) {
    if !job_sound.job_sound_encoder.is_empty() {
        job_arguments.push(forge_option_format("-c:a", job_stream));
        job_arguments.push(job_sound.job_sound_encoder.clone());
    }
    for job_setting in job_sound
        .job_sound_quality
        .iter()
        .chain(job_sound.job_sound_speed.iter())
        .chain(job_sound.job_sound_extras.iter())
    {
        job_arguments.push(forge_option_format(
            &job_setting.job_setting_option,
            job_stream,
        ));
        job_arguments.push(forge_value_format(&job_setting.job_setting_value));
    }
    if let Some(job_sample) = job_sound.job_sound_sample {
        job_arguments.push(forge_option_format("-ar", job_stream));
        job_arguments.push(format!("{job_sample}"));
    }
    if let Some(job_channel) = &job_sound.job_sound_channel {
        let (job_flag, job_value) = match job_channel {
            JobProcessChannel::JobChannelCount(job_count) => ("-ac", format!("{job_count}")),
            JobProcessChannel::JobChannelMono => ("-channel_layout", String::from("mono")),
            JobProcessChannel::JobChannelStereo => ("-channel_layout", String::from("stereo")),
            JobProcessChannel::JobChannelLayout(job_layout) => {
                ("-channel_layout", job_layout.clone())
            }
        };
        job_arguments.push(forge_option_format(job_flag, job_stream));
        job_arguments.push(job_value);
    }
}

fn forge_option_format(job_option: &str, job_stream: &str) -> String {
    if job_stream.is_empty() {
        return String::from(job_option);
    }
    if job_option.ends_with(":a") {
        format!("{job_option}{job_stream}")
    } else if job_option.contains(':') {
        String::from(job_option)
    } else {
        format!("{job_option}:a{job_stream}")
    }
}

pub(super) fn forge_value_format(job_value: &JobProcessValue) -> String {
    match job_value {
        JobProcessValue::JobValueWord(job_word) => job_word.clone(),
        JobProcessValue::JobValueNumber(job_number) => forge_number_format(*job_number),
    }
}

pub(super) fn forge_chain_write(job_chain: &JobProcessChain) -> String {
    let job_suffix = match &job_chain.job_chain_suffix {
        JobProcessSuffix::JobSuffixAbsence | JobProcessSuffix::JobSuffixMeasurement(None) => {
            String::new()
        }
        JobProcessSuffix::JobSuffixSummary => String::from(FORGE_SUMMARY_SUFFIX),
        JobProcessSuffix::JobSuffixMeasurement(Some(job_loudness)) => {
            forge_loudness_format(job_loudness)
        }
    };
    let mut job_filters: Vec<String> = Vec::new();
    for (job_index, job_entry) in job_chain.job_chain_entries.iter().enumerate() {
        let job_count = job_filters.len();
        forge_effect_append(&mut job_filters, job_entry);
        if job_chain.job_chain_position == Some(job_index) && job_filters.len() > job_count {
            if let Some(job_fragment) = job_filters.last_mut() {
                job_fragment.push_str(&job_suffix);
            }
        }
    }
    job_filters.join(",")
}

fn forge_effect_append(job_filters: &mut Vec<String>, job_output: &AcousticianOutput) {
    match &job_output.acoustician_output_stage {
        AcousticianStage::AcousticianStageVolume {
            acoustician_output_gain,
        } => job_filters.push(format!(
            "volume={}dB",
            forge_number_format(*acoustician_output_gain)
        )),
        AcousticianStage::AcousticianStageLoudness(AcousticianLeveling {
            acoustician_leveling_target,
            acoustician_leveling_peak,
            acoustician_leveling_range,
            ..
        }) => job_filters.push(format!(
            "loudnorm=I={}:TP={}:LRA={}",
            forge_number_format(*acoustician_leveling_target),
            forge_number_format(*acoustician_leveling_peak),
            forge_number_format(*acoustician_leveling_range)
        )),
        AcousticianStage::AcousticianStageDynamics(job_leveling) => {
            job_filters.push(forge_dynamic_format(job_leveling));
        }
        AcousticianStage::AcousticianStageNoise {
            acoustician_output_reduction,
            acoustician_output_threshold,
            acoustician_output_track,
            acoustician_output_grain,
            acoustician_output_smoothness,
            acoustician_output_adaptivity,
            acoustician_output_residual,
        } => {
            let job_grain = match *acoustician_output_grain {
                AcousticianGrain::AcousticianGrainVinyl => "vinyl",
                AcousticianGrain::AcousticianGrainShellac => "shellac",
                AcousticianGrain::AcousticianGrainWhite => "white",
            };
            let mut job_noise = format!(
                "afftdn=nr={}:nf={}:rf={}:ad={}:gs={}:nt={job_grain}",
                forge_number_format(*acoustician_output_reduction),
                forge_number_format(*acoustician_output_threshold),
                forge_number_format(*acoustician_output_residual),
                forge_number_format(*acoustician_output_adaptivity),
                forge_number_format(*acoustician_output_smoothness),
            );
            if *acoustician_output_track {
                job_noise.push_str(":tn=1");
            }
            job_filters.push(job_noise);
        }
        AcousticianStage::AcousticianStageHighpass(job_setting) => {
            forge_pass_append(job_filters, "highpass", job_setting);
        }
        AcousticianStage::AcousticianStageLowpass(job_setting) => {
            forge_pass_append(job_filters, "lowpass", job_setting);
        }
        AcousticianStage::AcousticianStageEqualizer {
            acoustician_output_bands,
        } => {
            for job_band in acoustician_output_bands {
                job_filters.push(format!(
                    "equalizer=f={}:t=q:w=1:g={}",
                    forge_number_format(job_band.acoustician_band_frequency),
                    forge_number_format(job_band.acoustician_band_gain)
                ));
            }
        }
    }
}

fn forge_loudness_format(job_loudness: &JobProcessLoudness) -> String {
    let JobProcessLoudness {
        job_loudness_level,
        job_loudness_peak,
        job_loudness_range,
        job_loudness_threshold,
        job_loudness_offset,
    } = job_loudness;
    format!(
        ":measured_I={job_loudness_level}:measured_TP={job_loudness_peak}\
         :measured_LRA={job_loudness_range}:measured_thresh={job_loudness_threshold}\
         :offset={job_loudness_offset}:linear=true"
    )
}

fn forge_dynamic_format(job_leveling: &AcousticianLeveling) -> String {
    let mut job_dynamic_argument = format!(
        "dynaudnorm=f={}:g={}:m={}:p=0.95",
        forge_number_format(job_leveling.acoustician_leveling_frame),
        forge_number_format(job_leveling.acoustician_leveling_gauss),
        forge_number_format(job_leveling.acoustician_leveling_gain),
    );
    let job_compression = job_leveling.acoustician_leveling_compress;
    if job_compression >= 3.0 {
        let _ = write!(
            job_dynamic_argument,
            ":s={}",
            forge_number_format(job_compression)
        );
    }

    job_dynamic_argument
}

fn forge_pass_append(
    job_filters: &mut Vec<String>,
    job_name: &str,
    job_setting: &AcousticianPassbandSetting,
) {
    let job_fragment = format!(
        "{job_name}=f={}:poles={}:width_type=q:width={}",
        forge_number_format(job_setting.acoustician_passband_frequency),
        job_setting.acoustician_passband_poles,
        forge_number_format(job_setting.acoustician_passband_resonance)
    );
    for _ in 0..job_setting.acoustician_passband_stages {
        job_filters.push(job_fragment.clone());
    }
}
