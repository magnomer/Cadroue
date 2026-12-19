use alloc::{format, string::String};
use cadroue_domain::notary::contract::NotaryRefusal;
use cadroue_domain::preset::contract::PresetDocument;
use cadroue_domain::waybill::contract::{
    WaybillEncoding, WaybillEncodingAudio, WaybillEncodingStream, WaybillEncodingVideo,
    WaybillFolderSelection,
};

use super::contract::{
    WharfEncoding, WharfEncodingAudio, WharfEncodingStream, WharfEncodingVideo, WharfProfile,
    WharfRefusal, WharfStream,
};

macro_rules! wharf_record_convert {
    ($wharf_to:ident, $wharf_from:ident, $wharf_left:ident <=> $wharf_right:ident {
        $($wharf_a:ident <=> $wharf_b:ident),+ $(,)?
    }) => {
        fn $wharf_to(wharf_value: $wharf_left) -> $wharf_right {
            $wharf_right { $($wharf_b: wharf_value.$wharf_a,)+ }
        }
        fn $wharf_from(wharf_value: $wharf_right) -> $wharf_left {
            $wharf_left { $($wharf_a: wharf_value.$wharf_b,)+ }
        }
    };
}

wharf_record_convert!(
    wharf_stream_convert,
    wharf_stream_read,
    WharfEncodingStream <=> WaybillEncodingStream {
    wharf_stream_selection <=> waybill_stream_selection,
    wharf_stream_mode <=> waybill_stream_mode,
    wharf_stream_encoder <=> waybill_stream_encoder,
    wharf_stream_rate <=> waybill_stream_rate,
    wharf_stream_quality <=> waybill_stream_quality,
    wharf_stream_speed <=> waybill_stream_speed,
    wharf_stream_extras <=> waybill_stream_extras,
});

pub(super) fn wharf_encoding_convert(wharf_encoding: WharfEncoding) -> WaybillEncoding {
    WaybillEncoding {
        waybill_encoding_pattern: wharf_encoding.wharf_encoding_pattern,
        waybill_encoding_container: wharf_encoding.wharf_encoding_container,
        waybill_encoding_extension: wharf_encoding.wharf_encoding_extension,
        waybill_encoding_location: wharf_encoding.wharf_encoding_location,
        waybill_encoding_folder: wharf_encoding.wharf_encoding_folder,
        waybill_encoding_video: WaybillEncodingVideo {
            waybill_video_stream: wharf_stream_convert(
                wharf_encoding.wharf_encoding_video.wharf_video_stream,
            ),
            waybill_video_size: wharf_encoding.wharf_encoding_video.wharf_video_size,
            waybill_reactive_sizing: wharf_encoding.wharf_encoding_video.wharf_reactive_sizing,
            waybill_video_fps: wharf_encoding.wharf_encoding_video.wharf_video_fps,
            waybill_video_pixel: wharf_encoding.wharf_encoding_video.wharf_video_pixel,
        },
        waybill_encoding_audio: WaybillEncodingAudio {
            waybill_audio_stream: wharf_stream_convert(
                wharf_encoding.wharf_encoding_audio.wharf_audio_stream,
            ),
            waybill_audio_sample: wharf_encoding.wharf_encoding_audio.wharf_audio_sample,
            waybill_audio_channels: wharf_encoding.wharf_encoding_audio.wharf_audio_channels,
        },
        waybill_encoding_profile: wharf_encoding.wharf_encoding_profile,
        waybill_encoding_collision: wharf_encoding.wharf_encoding_collision,
        waybill_encoding_suffix: wharf_encoding.wharf_encoding_suffix,
    }
}

pub(super) fn wharf_encoding_build(wharf_encoding: WaybillEncoding) -> WharfEncoding {
    WharfEncoding {
        wharf_encoding_pattern: wharf_encoding.waybill_encoding_pattern,
        wharf_encoding_container: wharf_encoding.waybill_encoding_container,
        wharf_encoding_extension: wharf_encoding.waybill_encoding_extension,
        wharf_encoding_location: wharf_encoding.waybill_encoding_location,
        wharf_encoding_folder: wharf_encoding.waybill_encoding_folder,
        wharf_encoding_video: WharfEncodingVideo {
            wharf_video_stream: wharf_stream_read(
                wharf_encoding.waybill_encoding_video.waybill_video_stream,
            ),
            wharf_video_size: wharf_encoding.waybill_encoding_video.waybill_video_size,
            wharf_reactive_sizing: wharf_encoding
                .waybill_encoding_video
                .waybill_reactive_sizing,
            wharf_video_fps: wharf_encoding.waybill_encoding_video.waybill_video_fps,
            wharf_video_pixel: wharf_encoding.waybill_encoding_video.waybill_video_pixel,
        },
        wharf_encoding_audio: WharfEncodingAudio {
            wharf_audio_stream: wharf_stream_read(
                wharf_encoding.waybill_encoding_audio.waybill_audio_stream,
            ),
            wharf_audio_sample: wharf_encoding.waybill_encoding_audio.waybill_audio_sample,
            wharf_audio_channels: wharf_encoding.waybill_encoding_audio.waybill_audio_channels,
        },
        wharf_encoding_profile: wharf_encoding.waybill_encoding_profile,
        wharf_encoding_collision: wharf_encoding.waybill_encoding_collision,
        wharf_encoding_suffix: wharf_encoding.waybill_encoding_suffix,
    }
}

pub(super) fn wharf_profile_convert(wharf_profile: &WharfProfile) -> PresetDocument {
    PresetDocument {
        preset_name: wharf_profile.wharf_profile_name.clone(),
        preset_group: None,
        preset_encoding: wharf_encoding_convert(wharf_profile.wharf_profile_encoding.clone()),
        preset_folders: WaybillFolderSelection {
            waybill_folder_subfolder: wharf_profile
                .wharf_profile_folders
                .wharf_folder_subfolder
                .clone(),
            waybill_folder_sibling: wharf_profile
                .wharf_profile_folders
                .wharf_folder_sibling
                .clone(),
            waybill_folder_custom: wharf_profile
                .wharf_profile_folders
                .wharf_folder_custom
                .clone(),
        },
        preset_output_suffix: wharf_profile.wharf_output_suffix.clone(),
        preset_source_suffix: wharf_profile.wharf_source_suffix.clone(),
    }
}

pub(super) fn wharf_probe_convert(
    wharf_source: &str,
    wharf_refusal: NotaryRefusal,
    wharf_cancellation: bool,
) -> WharfRefusal {
    use NotaryRefusal::*;
    if wharf_cancellation {
        return WharfRefusal::WharfRefusalCancellation;
    }
    let wharf_diagnostic = match wharf_refusal_find(&wharf_refusal) {
        NotaryRefusalCancellation(_) => return WharfRefusal::WharfRefusalCancellation,
        NotaryRefusalInvocation(wharf_detail)
        | NotaryRefusalUnavailability(wharf_detail)
        | NotaryRefusalMedia(wharf_detail)
        | NotaryRefusalResponse(wharf_detail)
        | NotaryRefusalLimit(wharf_detail)
        | NotaryRefusalTimeout(wharf_detail) => wharf_detail,
        NotaryRefusalCleanup(wharf_cleanup) => &wharf_cleanup.notary_cleanup_diagnostic,
    };
    WharfRefusal::WharfRefusalFailure(format!(
        "Could not probe merge source '{wharf_source}': {}",
        wharf_diagnostic.notary_diagnostic_detail
    ))
}

fn wharf_optional_resolve<Value>(
    wharf_result: Result<Value, NotaryRefusal>,
    wharf_cancellation: bool,
) -> Result<Option<Value>, WharfRefusal> {
    match wharf_result {
        Ok(_) if wharf_cancellation => Err(WharfRefusal::WharfRefusalCancellation),
        Ok(wharf_value) => Ok(Some(wharf_value)),
        Err(wharf_refusal) => match wharf_refusal_find(&wharf_refusal) {
            NotaryRefusal::NotaryRefusalCancellation(_) => {
                Err(WharfRefusal::WharfRefusalCancellation)
            }
            _ if wharf_cancellation => Err(WharfRefusal::WharfRefusalCancellation),
            NotaryRefusal::NotaryRefusalUnavailability(wharf_diagnostic) => {
                let wharf_detail = &wharf_diagnostic.notary_diagnostic_detail;
                Err(WharfRefusal::WharfRefusalFailure(
                    if wharf_detail.trim().is_empty() {
                        String::from("Media probe is unavailable.")
                    } else {
                        wharf_detail.clone()
                    },
                ))
            }
            _ => Ok(None),
        },
    }
}

pub(super) fn wharf_observation_resolve<Value>(
    wharf_result: Result<Value, NotaryRefusal>,
    wharf_cancellation: bool,
    wharf_explicit_flag: bool,
) -> Result<Option<Value>, WharfRefusal> {
    match wharf_optional_resolve(wharf_result, wharf_cancellation)? {
        Some(wharf_value) => Ok(Some(wharf_value)),
        None if wharf_explicit_flag => Err(WharfRefusal::WharfRefusalFailure(String::from(
            "Media probe failed.",
        ))),
        None => Ok(None),
    }
}

fn wharf_refusal_find(mut wharf_refusal: &NotaryRefusal) -> &NotaryRefusal {
    while let NotaryRefusal::NotaryRefusalCleanup(wharf_cleanup) = wharf_refusal {
        wharf_refusal = &wharf_cleanup.notary_cleanup_initiator;
    }
    wharf_refusal
}

pub(super) fn wharf_word_read(wharf_stream: WharfStream) -> &'static str {
    match wharf_stream {
        WharfStream::WharfStreamVideo => "video",
        WharfStream::WharfStreamAudio => "audio",
    }
}
