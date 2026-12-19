use alloc::{string::String, vec::Vec};

use crate::forge::contract::job_process::{
    JobProcessAudio, JobProcessChannel, JobProcessSetting, JobProcessSound, JobProcessValue,
};
use crate::outfitter::contract::{GrammarianControl, GrammarianDescription, GrammarianMode};
use crate::waybill::contract::{WaybillEncodingAudio, WaybillItem};

use super::{ForgeAudioEvidence, ForgeDisposition};

const FORGE_NONE_WORD: &str = "none";

pub(super) fn forge_audio_resolve(
    forge_item: &WaybillItem,
    forge_evidence: &ForgeAudioEvidence,
    forge_muxer_flag: bool,
) -> JobProcessAudio {
    let forge_audio = &forge_item.waybill_output.waybill_encoding_audio;
    let forge_entirety = forge_evidence.forge_audio_entirety;
    match forge_evidence.forge_audio_disposition {
        ForgeDisposition::ForgeExclusion => return JobProcessAudio::JobAudioExclusion,
        ForgeDisposition::ForgeCopying if !forge_muxer_flag => {
            return JobProcessAudio::JobAudioCopying {
                job_audio_entirety: forge_entirety,
            };
        }
        _ => {}
    }
    let forge_source = &forge_evidence.forge_audio_evidence;
    let (forge_name, forge_description, forge_setting) = if forge_muxer_flag {
        (
            forge_source.outfitter_muxer_name.as_str(),
            &forge_source.outfitter_muxer_description,
            forge_source.outfitter_muxer_setting.as_ref(),
        )
    } else {
        (
            forge_source.outfitter_audio_name.as_str(),
            &forge_source.outfitter_audio_description,
            forge_source.outfitter_audio_setting.as_ref(),
        )
    };
    JobProcessAudio::JobAudioEncoding(forge_sound_create(
        forge_audio,
        forge_name,
        forge_description,
        forge_setting,
        forge_entirety,
        forge_evidence,
    ))
}

pub(super) fn forge_speed_read(
    forge_description: &GrammarianDescription,
    forge_speed: &str,
) -> Option<JobProcessSetting> {
    let forge_speed = forge_speed.trim();
    forge_description
        .grammarian_description_speed
        .as_ref()
        .filter(|_| !forge_speed.is_empty())
        .map(|forge_field| JobProcessSetting {
            job_setting_option: forge_field.grammarian_field_token.clone(),
            job_setting_value: JobProcessValue::JobValueWord(String::from(forge_speed)),
        })
}

pub(super) fn forge_extras_read(
    forge_extras: &[(String, String)],
    forge_conflicts: &[String],
) -> Vec<JobProcessSetting> {
    forge_extras
        .iter()
        .filter(|(forge_extra_key, forge_extra_value)| {
            let forge_extra_value = forge_extra_value.trim();
            !forge_extra_value.is_empty()
                && !forge_extra_value.eq_ignore_ascii_case(FORGE_NONE_WORD)
                && !forge_conflicts
                    .iter()
                    .any(|forge_conflict| forge_conflict == forge_extra_key)
        })
        .map(|(forge_extra_key, forge_extra_value)| JobProcessSetting {
            job_setting_option: forge_extra_key.clone(),
            job_setting_value: JobProcessValue::JobValueWord(String::from(
                forge_extra_value.trim(),
            )),
        })
        .collect()
}

fn forge_sound_create(
    forge_audio: &WaybillEncodingAudio,
    forge_name: &str,
    forge_description: &GrammarianDescription,
    forge_setting: Option<&GrammarianMode>,
    forge_entirety: bool,
    forge_evidence: &ForgeAudioEvidence,
) -> JobProcessSound {
    let forge_audio_stream = &forge_audio.waybill_audio_stream;
    JobProcessSound {
        job_sound_entirety: forge_entirety,
        job_sound_encoder: String::from(forge_name),
        job_sound_quality: forge_setting.and_then(|forge_mode| {
            forge_quality_resolve(forge_mode, &forge_audio_stream.waybill_stream_quality)
        }),
        job_sound_speed: forge_speed_read(
            forge_description,
            &forge_audio_stream.waybill_stream_speed,
        ),
        job_sound_extras: forge_extras_read(&forge_audio_stream.waybill_stream_extras, &[]),
        job_sound_sample: (!forge_evidence.forge_sample_source)
            .then(|| forge_audio.waybill_audio_sample.trim().parse::<i32>().ok())
            .flatten(),
        job_sound_channel: forge_channel_read(forge_audio, forge_evidence),
    }
}

pub(super) fn forge_quality_resolve(
    forge_mode: &GrammarianMode,
    forge_quality: &str,
) -> Option<JobProcessSetting> {
    let forge_quality_option = forge_mode.grammarian_mode_quality.as_ref()?;
    let forge_value = forge_quality.trim();
    let forge_value = if forge_value.is_empty() {
        match &forge_quality_option.grammarian_quality_control {
            GrammarianControl::GrammarianControlScale(forge_scale) => {
                JobProcessValue::JobValueNumber(forge_scale.grammarian_scale_default)
            }
            GrammarianControl::GrammarianControlBitrate {
                grammarian_control_default,
                ..
            } => {
                if grammarian_control_default.is_empty() {
                    return None;
                }
                JobProcessValue::JobValueWord(grammarian_control_default.clone())
            }
        }
    } else {
        JobProcessValue::JobValueWord(String::from(forge_value))
    };
    Some(JobProcessSetting {
        job_setting_option: forge_quality_option.grammarian_quality_option.clone(),
        job_setting_value: forge_value,
    })
}

fn forge_channel_read(
    forge_audio: &WaybillEncodingAudio,
    forge_evidence: &ForgeAudioEvidence,
) -> Option<JobProcessChannel> {
    let forge_channels = forge_audio.waybill_audio_channels.trim();
    if forge_channels.is_empty() || forge_evidence.forge_channels_source {
        return None;
    }
    if let Ok(forge_count) = forge_channels.parse::<i32>()
        && forge_count > 0
    {
        return Some(JobProcessChannel::JobChannelCount(forge_count));
    }
    if forge_channels.eq_ignore_ascii_case("Mono") {
        return Some(JobProcessChannel::JobChannelMono);
    }
    if forge_channels.eq_ignore_ascii_case("Stereo") {
        return Some(JobProcessChannel::JobChannelStereo);
    }
    Some(JobProcessChannel::JobChannelLayout(String::from(
        forge_channels,
    )))
}
