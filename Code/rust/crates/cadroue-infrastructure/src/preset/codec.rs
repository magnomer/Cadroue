use alloc::{string::String, vec::Vec};

use cadroue_domain::preset::contract::{PresetDocument, PresetStoreRefusal};
use cadroue_domain::waybill::contract::{
    WaybillEncoding, WaybillEncodingAudio, WaybillEncodingStream, WaybillEncodingVideo,
    WaybillFolderSelection,
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
struct PresetPayload {
    #[serde(rename = "name")]
    preset_payload_name: String,
    #[serde(rename = "encoding")]
    preset_payload_encoding: PresetEncodingPayload,
    #[serde(rename = "folders")]
    preset_payload_folders: PresetFolderPayload,
    #[serde(rename = "output_suffix")]
    preset_output_suffix: String,
    #[serde(rename = "source_suffix")]
    preset_source_suffix: String,
}

#[derive(Deserialize, Serialize)]
struct PresetFolderPayload {
    #[serde(rename = "subfolder")]
    preset_folder_subfolder: String,
    #[serde(rename = "sibling")]
    preset_folder_sibling: String,
    #[serde(rename = "custom")]
    preset_folder_custom: String,
}

#[derive(Deserialize, Serialize)]
struct PresetEncodingPayload {
    #[serde(rename = "pattern")]
    preset_encoding_pattern: String,
    #[serde(rename = "container")]
    preset_encoding_container: String,
    #[serde(rename = "extension")]
    preset_encoding_extension: String,
    #[serde(rename = "location")]
    preset_encoding_location: String,
    #[serde(rename = "folder")]
    preset_encoding_folder: String,
    #[serde(rename = "video")]
    preset_encoding_video: PresetVideoPayload,
    #[serde(rename = "audio")]
    preset_encoding_audio: PresetAudioPayload,
    #[serde(rename = "profile")]
    preset_encoding_profile: String,
    #[serde(rename = "collision")]
    preset_encoding_collision: String,
    #[serde(rename = "suffix")]
    preset_encoding_suffix: String,
}

#[derive(Deserialize, Serialize)]
struct PresetStreamPayload {
    #[serde(rename = "selection")]
    preset_stream_selection: String,
    #[serde(rename = "mode")]
    preset_stream_mode: String,
    #[serde(rename = "encoder")]
    preset_stream_encoder: String,
    #[serde(rename = "rate")]
    preset_stream_rate: String,
    #[serde(rename = "quality")]
    preset_stream_quality: String,
    #[serde(rename = "speed")]
    preset_stream_speed: String,
    #[serde(rename = "extras", default)]
    preset_stream_extras: Vec<(String, String)>,
}

#[derive(Deserialize, Serialize)]
struct PresetVideoPayload {
    #[serde(rename = "stream")]
    preset_video_stream: PresetStreamPayload,
    #[serde(rename = "size")]
    preset_video_size: String,
    #[serde(rename = "reactive_sizing")]
    preset_reactive_sizing: bool,
    #[serde(rename = "fps")]
    preset_video_fps: String,
    #[serde(rename = "pixel")]
    preset_video_pixel: String,
}

#[derive(Deserialize, Serialize)]
struct PresetAudioPayload {
    #[serde(rename = "stream")]
    preset_audio_stream: PresetStreamPayload,
    #[serde(rename = "sample")]
    preset_audio_sample: String,
    #[serde(rename = "channels")]
    preset_audio_channels: String,
}

fn preset_body_parse<Value: serde::de::DeserializeOwned>(
    preset_content: &str,
) -> Result<Value, PresetStoreRefusal> {
    let preset_clean_content = preset_content
        .strip_prefix('\u{FEFF}')
        .unwrap_or(preset_content);
    serde_json::from_str(preset_clean_content)
        .map_err(|_| PresetStoreRefusal::PresetRefusalMalformation)
}

fn preset_body_format<Value: Serialize>(
    preset_value: &Value,
) -> Result<String, PresetStoreRefusal> {
    serde_json::to_string_pretty(preset_value)
        .map_err(|_| PresetStoreRefusal::PresetRefusalMalformation)
}

pub(super) fn preset_collection_parse(
    preset_content: &str,
) -> Result<Vec<PresetDocument>, PresetStoreRefusal> {
    let preset_items: Vec<PresetPayload> = preset_body_parse(preset_content)?;
    preset_items
        .into_iter()
        .map(|preset_item| {
            let mut preset_document = preset_payload_parse(preset_item);
            let preset_clean_name = preset_document.preset_name.trim();
            if preset_clean_name.is_empty() {
                return Err(PresetStoreRefusal::PresetRefusalMalformation);
            }
            preset_document.preset_name = String::from(preset_clean_name);
            Ok(preset_document)
        })
        .collect()
}

pub(super) fn preset_collection_format(
    preset_documents: &[PresetDocument],
) -> Result<String, PresetStoreRefusal> {
    let preset_items: Vec<PresetPayload> =
        preset_documents.iter().map(preset_payload_format).collect();
    preset_body_format(&preset_items)
}

pub(super) fn preset_entry_parse(
    preset_content: &str,
) -> Result<PresetDocument, PresetStoreRefusal> {
    preset_body_parse(preset_content).map(preset_payload_parse)
}

pub(super) fn preset_entry_format(
    preset_document: &PresetDocument,
) -> Result<String, PresetStoreRefusal> {
    preset_body_format(&preset_payload_format(preset_document))
}

fn preset_payload_parse(preset_payload: PresetPayload) -> PresetDocument {
    let preset_encoding = preset_payload.preset_payload_encoding;
    let preset_video = preset_encoding.preset_encoding_video;
    let preset_audio = preset_encoding.preset_encoding_audio;
    let preset_folders = preset_payload.preset_payload_folders;
    PresetDocument {
        preset_name: preset_payload.preset_payload_name,
        preset_group: None,
        preset_encoding: WaybillEncoding {
            waybill_encoding_pattern: preset_encoding.preset_encoding_pattern,
            waybill_encoding_container: preset_encoding.preset_encoding_container,
            waybill_encoding_extension: preset_encoding.preset_encoding_extension,
            waybill_encoding_location: preset_encoding.preset_encoding_location,
            waybill_encoding_folder: preset_encoding.preset_encoding_folder,
            waybill_encoding_video: WaybillEncodingVideo {
                waybill_video_stream: preset_stream_parse(preset_video.preset_video_stream),
                waybill_video_size: preset_video.preset_video_size,
                waybill_reactive_sizing: preset_video.preset_reactive_sizing,
                waybill_video_fps: preset_video.preset_video_fps,
                waybill_video_pixel: preset_video.preset_video_pixel,
            },
            waybill_encoding_audio: WaybillEncodingAudio {
                waybill_audio_stream: preset_stream_parse(preset_audio.preset_audio_stream),
                waybill_audio_sample: preset_audio.preset_audio_sample,
                waybill_audio_channels: preset_audio.preset_audio_channels,
            },
            waybill_encoding_profile: preset_encoding.preset_encoding_profile,
            waybill_encoding_collision: preset_encoding.preset_encoding_collision,
            waybill_encoding_suffix: preset_encoding.preset_encoding_suffix,
        },
        preset_folders: WaybillFolderSelection {
            waybill_folder_subfolder: preset_folders.preset_folder_subfolder,
            waybill_folder_sibling: preset_folders.preset_folder_sibling,
            waybill_folder_custom: preset_folders.preset_folder_custom,
        },
        preset_output_suffix: preset_payload.preset_output_suffix,
        preset_source_suffix: preset_payload.preset_source_suffix,
    }
}

fn preset_payload_format(preset_document: &PresetDocument) -> PresetPayload {
    let preset_encoding = &preset_document.preset_encoding;
    let preset_video = &preset_encoding.waybill_encoding_video;
    let preset_audio = &preset_encoding.waybill_encoding_audio;
    let preset_folders = &preset_document.preset_folders;
    PresetPayload {
        preset_payload_name: preset_document.preset_name.clone(),
        preset_payload_encoding: PresetEncodingPayload {
            preset_encoding_pattern: preset_encoding.waybill_encoding_pattern.clone(),
            preset_encoding_container: preset_encoding.waybill_encoding_container.clone(),
            preset_encoding_extension: preset_encoding.waybill_encoding_extension.clone(),
            preset_encoding_location: preset_encoding.waybill_encoding_location.clone(),
            preset_encoding_folder: preset_encoding.waybill_encoding_folder.clone(),
            preset_encoding_video: PresetVideoPayload {
                preset_video_stream: preset_stream_format(&preset_video.waybill_video_stream),
                preset_video_size: preset_video.waybill_video_size.clone(),
                preset_reactive_sizing: preset_video.waybill_reactive_sizing,
                preset_video_fps: preset_video.waybill_video_fps.clone(),
                preset_video_pixel: preset_video.waybill_video_pixel.clone(),
            },
            preset_encoding_audio: PresetAudioPayload {
                preset_audio_stream: preset_stream_format(&preset_audio.waybill_audio_stream),
                preset_audio_sample: preset_audio.waybill_audio_sample.clone(),
                preset_audio_channels: preset_audio.waybill_audio_channels.clone(),
            },
            preset_encoding_profile: preset_encoding.waybill_encoding_profile.clone(),
            preset_encoding_collision: preset_encoding.waybill_encoding_collision.clone(),
            preset_encoding_suffix: preset_encoding.waybill_encoding_suffix.clone(),
        },
        preset_payload_folders: PresetFolderPayload {
            preset_folder_subfolder: preset_folders.waybill_folder_subfolder.clone(),
            preset_folder_sibling: preset_folders.waybill_folder_sibling.clone(),
            preset_folder_custom: preset_folders.waybill_folder_custom.clone(),
        },
        preset_output_suffix: preset_document.preset_output_suffix.clone(),
        preset_source_suffix: preset_document.preset_source_suffix.clone(),
    }
}

fn preset_stream_parse(preset_payload: PresetStreamPayload) -> WaybillEncodingStream {
    WaybillEncodingStream {
        waybill_stream_selection: preset_payload.preset_stream_selection,
        waybill_stream_mode: preset_payload.preset_stream_mode,
        waybill_stream_encoder: preset_payload.preset_stream_encoder,
        waybill_stream_rate: preset_payload.preset_stream_rate,
        waybill_stream_quality: preset_payload.preset_stream_quality,
        waybill_stream_speed: preset_payload.preset_stream_speed,
        waybill_stream_extras: preset_payload.preset_stream_extras,
    }
}

fn preset_stream_format(preset_stream: &WaybillEncodingStream) -> PresetStreamPayload {
    PresetStreamPayload {
        preset_stream_selection: preset_stream.waybill_stream_selection.clone(),
        preset_stream_mode: preset_stream.waybill_stream_mode.clone(),
        preset_stream_encoder: preset_stream.waybill_stream_encoder.clone(),
        preset_stream_rate: preset_stream.waybill_stream_rate.clone(),
        preset_stream_quality: preset_stream.waybill_stream_quality.clone(),
        preset_stream_speed: preset_stream.waybill_stream_speed.clone(),
        preset_stream_extras: preset_stream.waybill_stream_extras.clone(),
    }
}
