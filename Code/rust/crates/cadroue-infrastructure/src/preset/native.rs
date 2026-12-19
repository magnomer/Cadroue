use alloc::{collections::BTreeMap, string::String, vec::Vec};

use cadroue_domain::preset::contract::{PresetDocument, PresetStoreRefusal};
use cadroue_domain::waybill::contract::{
    WaybillEncoding, WaybillEncodingAudio, WaybillEncodingStream, WaybillEncodingVideo,
    WaybillFolderSelection,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct PresetNativePayload {
    #[serde(rename = "LPresetName", default)]
    preset_native_name: String,
    #[serde(rename = "LPresetDisplay", default)]
    preset_native_pattern: String,
    #[serde(rename = "LPresetContainer", default)]
    preset_native_container: String,
    #[serde(rename = "LPresetExtension", default)]
    preset_native_extension: String,
    #[serde(rename = "LPresetCollision", default)]
    preset_native_collision: String,
    #[serde(rename = "LPresetCollisionSuffix", default)]
    preset_native_suffix: String,
    #[serde(rename = "LPresetOutputSuffix", default)]
    preset_output_suffix: String,
    #[serde(rename = "LPresetSourceSuffix", default)]
    preset_source_suffix: String,
    #[serde(rename = "LPresetLocation", default)]
    preset_native_location: String,
    #[serde(rename = "LPresetLocationFolder", default)]
    preset_location_folder: String,
    #[serde(rename = "LPresetLocationSubfolder", default)]
    preset_location_subfolder: String,
    #[serde(rename = "LPresetLocationSibling", default)]
    preset_location_sibling: String,
    #[serde(rename = "LPresetLocationCustom", default)]
    preset_location_custom: String,
    #[serde(rename = "LPresetVideo")]
    preset_native_video: PresetNativeVideo,
    #[serde(rename = "LPresetAudio")]
    preset_native_audio: PresetNativeAudio,
}

#[derive(Deserialize)]
struct PresetNativeVideo {
    #[serde(rename = "LPresetStream", default)]
    preset_video_stream: String,
    #[serde(rename = "LPresetMode", default)]
    preset_video_mode: String,
    #[serde(rename = "LPresetEncoder", default)]
    preset_video_encoder: String,
    #[serde(rename = "LPresetRateControl", default)]
    preset_video_rate: String,
    #[serde(rename = "LPresetQuality", default)]
    preset_video_quality: String,
    #[serde(rename = "LPresetSpeedPreset", default)]
    preset_video_speed: String,
    #[serde(rename = "LPresetSize", default)]
    preset_video_size: String,
    #[serde(rename = "LPresetSizeReactive", default)]
    preset_reactive_sizing: bool,
    #[serde(rename = "LPresetFps", default)]
    preset_video_fps: String,
    #[serde(rename = "LPresetPixelLayout", default)]
    preset_video_pixel: String,
    #[serde(rename = "LPresetExtras", default)]
    preset_video_extras: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct PresetNativeAudio {
    #[serde(rename = "LPresetStream", default)]
    preset_audio_stream: String,
    #[serde(rename = "LPresetMode", default)]
    preset_audio_mode: String,
    #[serde(rename = "LPresetEncoder", default)]
    preset_audio_encoder: String,
    #[serde(rename = "LPresetRateControl", default)]
    preset_audio_rate: String,
    #[serde(rename = "LPresetQuality", default)]
    preset_audio_quality: String,
    #[serde(rename = "LPresetSpeed", default)]
    preset_audio_speed: String,
    #[serde(rename = "LPresetExtras", default)]
    preset_audio_extras: BTreeMap<String, String>,
    #[serde(rename = "LPresetSampleRate", default)]
    preset_audio_sample: String,
    #[serde(rename = "LPresetChannels", default)]
    preset_audio_channels: String,
}

pub(super) fn preset_native_load(
    preset_native_files: &[(&str, &str)],
) -> Result<Vec<PresetDocument>, PresetStoreRefusal> {
    preset_native_files
        .iter()
        .map(|(preset_native_group, preset_native_body)| {
            preset_record_parse(preset_native_group, preset_native_body)
        })
        .collect()
}

fn preset_record_parse(
    preset_native_group: &str,
    preset_native_body: &str,
) -> Result<PresetDocument, PresetStoreRefusal> {
    let preset_clean_body = preset_native_body
        .strip_prefix('\u{FEFF}')
        .unwrap_or(preset_native_body);
    let preset_payload: PresetNativePayload = serde_json::from_str(preset_clean_body)
        .map_err(|_| PresetStoreRefusal::PresetRefusalMalformation)?;
    let preset_clean_name = preset_payload.preset_native_name.trim();
    if preset_clean_name.is_empty() {
        return Err(PresetStoreRefusal::PresetRefusalMalformation);
    }
    let preset_name = String::from(preset_clean_name);
    Ok(PresetDocument {
        preset_group: Some(String::from(preset_native_group)),
        preset_encoding: WaybillEncoding {
            waybill_encoding_pattern: preset_payload.preset_native_pattern,
            waybill_encoding_container: preset_payload.preset_native_container,
            waybill_encoding_extension: preset_payload.preset_native_extension,
            waybill_encoding_location: preset_payload.preset_native_location,
            waybill_encoding_folder: preset_payload.preset_location_folder,
            waybill_encoding_video: preset_video_read(preset_payload.preset_native_video),
            waybill_encoding_audio: preset_audio_read(preset_payload.preset_native_audio),
            waybill_encoding_profile: preset_name.clone(),
            waybill_encoding_collision: preset_payload.preset_native_collision,
            waybill_encoding_suffix: preset_payload.preset_native_suffix,
        },
        preset_folders: WaybillFolderSelection {
            waybill_folder_subfolder: preset_payload.preset_location_subfolder,
            waybill_folder_sibling: preset_payload.preset_location_sibling,
            waybill_folder_custom: preset_payload.preset_location_custom,
        },
        preset_output_suffix: preset_payload.preset_output_suffix,
        preset_source_suffix: preset_payload.preset_source_suffix,
        preset_name,
    })
}

fn preset_video_read(preset_video: PresetNativeVideo) -> WaybillEncodingVideo {
    WaybillEncodingVideo {
        waybill_video_stream: WaybillEncodingStream {
            waybill_stream_selection: preset_video.preset_video_stream,
            waybill_stream_mode: preset_video.preset_video_mode,
            waybill_stream_encoder: preset_video.preset_video_encoder,
            waybill_stream_rate: preset_video.preset_video_rate,
            waybill_stream_quality: preset_video.preset_video_quality,
            waybill_stream_speed: preset_video.preset_video_speed,
            waybill_stream_extras: preset_extras_read(preset_video.preset_video_extras),
        },
        waybill_video_size: preset_video.preset_video_size,
        waybill_reactive_sizing: preset_video.preset_reactive_sizing,
        waybill_video_fps: preset_video.preset_video_fps,
        waybill_video_pixel: preset_video.preset_video_pixel,
    }
}

fn preset_audio_read(preset_audio: PresetNativeAudio) -> WaybillEncodingAudio {
    WaybillEncodingAudio {
        waybill_audio_stream: WaybillEncodingStream {
            waybill_stream_selection: preset_audio.preset_audio_stream,
            waybill_stream_mode: preset_audio.preset_audio_mode,
            waybill_stream_encoder: preset_audio.preset_audio_encoder,
            waybill_stream_rate: preset_audio.preset_audio_rate,
            waybill_stream_quality: preset_audio.preset_audio_quality,
            waybill_stream_speed: preset_audio.preset_audio_speed,
            waybill_stream_extras: preset_extras_read(preset_audio.preset_audio_extras),
        },
        waybill_audio_sample: preset_audio.preset_audio_sample,
        waybill_audio_channels: preset_audio.preset_audio_channels,
    }
}

fn preset_extras_read(preset_extras: BTreeMap<String, String>) -> Vec<(String, String)> {
    preset_extras
        .into_iter()
        .filter(|(preset_key, _)| !preset_key.is_empty())
        .collect()
}
