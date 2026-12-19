use cadroue_domain::preset::contract::PresetDocument;
use cadroue_domain::waybill::contract::{
    WaybillEncoding, WaybillEncodingAudio, WaybillEncodingStream, WaybillEncodingVideo,
    WaybillFolderSelection,
};

use super::contract::{
    FormularyAudio, FormularyEncoding, FormularyEntry, FormularyFolder, FormularyStream,
    FormularyVideo,
};

pub(super) fn formulary_entry_convert(formulary_preset: PresetDocument) -> FormularyEntry {
    FormularyEntry {
        formulary_entry_name: formulary_preset.preset_name,
        formulary_entry_group: formulary_preset.preset_group,
        formulary_entry_encoding: formulary_encoding_read(formulary_preset.preset_encoding),
        formulary_entry_folder: FormularyFolder {
            formulary_folder_subfolder: formulary_preset.preset_folders.waybill_folder_subfolder,
            formulary_folder_sibling: formulary_preset.preset_folders.waybill_folder_sibling,
            formulary_folder_custom: formulary_preset.preset_folders.waybill_folder_custom,
        },
        formulary_output_suffix: formulary_preset.preset_output_suffix,
        formulary_source_suffix: formulary_preset.preset_source_suffix,
    }
}

pub(super) fn formulary_preset_convert(formulary_entry: &FormularyEntry) -> PresetDocument {
    PresetDocument {
        preset_name: formulary_entry.formulary_entry_name.clone(),
        preset_group: formulary_entry.formulary_entry_group.clone(),
        preset_encoding: formulary_encoding_convert(&formulary_entry.formulary_entry_encoding),
        preset_folders: WaybillFolderSelection {
            waybill_folder_subfolder: formulary_entry
                .formulary_entry_folder
                .formulary_folder_subfolder
                .clone(),
            waybill_folder_sibling: formulary_entry
                .formulary_entry_folder
                .formulary_folder_sibling
                .clone(),
            waybill_folder_custom: formulary_entry
                .formulary_entry_folder
                .formulary_folder_custom
                .clone(),
        },
        preset_output_suffix: formulary_entry.formulary_output_suffix.clone(),
        preset_source_suffix: formulary_entry.formulary_source_suffix.clone(),
    }
}

fn formulary_encoding_read(formulary_encoding: WaybillEncoding) -> FormularyEncoding {
    FormularyEncoding {
        formulary_encoding_pattern: formulary_encoding.waybill_encoding_pattern,
        formulary_encoding_container: formulary_encoding.waybill_encoding_container,
        formulary_encoding_extension: formulary_encoding.waybill_encoding_extension,
        formulary_encoding_location: formulary_encoding.waybill_encoding_location,
        formulary_encoding_folder: formulary_encoding.waybill_encoding_folder,
        formulary_encoding_video: FormularyVideo {
            formulary_video_stream: formulary_stream_read(
                formulary_encoding
                    .waybill_encoding_video
                    .waybill_video_stream,
            ),
            formulary_video_size: formulary_encoding.waybill_encoding_video.waybill_video_size,
            formulary_video_reactivity: formulary_encoding
                .waybill_encoding_video
                .waybill_reactive_sizing,
            formulary_video_framerate: formulary_encoding.waybill_encoding_video.waybill_video_fps,
            formulary_video_pixel: formulary_encoding
                .waybill_encoding_video
                .waybill_video_pixel,
        },
        formulary_encoding_audio: FormularyAudio {
            formulary_audio_stream: formulary_stream_read(
                formulary_encoding
                    .waybill_encoding_audio
                    .waybill_audio_stream,
            ),
            formulary_audio_sample: formulary_encoding
                .waybill_encoding_audio
                .waybill_audio_sample,
            formulary_audio_channel: formulary_encoding
                .waybill_encoding_audio
                .waybill_audio_channels,
        },
        formulary_encoding_profile: formulary_encoding.waybill_encoding_profile,
        formulary_encoding_collision: formulary_encoding.waybill_encoding_collision,
        formulary_encoding_suffix: formulary_encoding.waybill_encoding_suffix,
    }
}

fn formulary_encoding_convert(formulary_encoding: &FormularyEncoding) -> WaybillEncoding {
    WaybillEncoding {
        waybill_encoding_pattern: formulary_encoding.formulary_encoding_pattern.clone(),
        waybill_encoding_container: formulary_encoding.formulary_encoding_container.clone(),
        waybill_encoding_extension: formulary_encoding.formulary_encoding_extension.clone(),
        waybill_encoding_location: formulary_encoding.formulary_encoding_location.clone(),
        waybill_encoding_folder: formulary_encoding.formulary_encoding_folder.clone(),
        waybill_encoding_video: WaybillEncodingVideo {
            waybill_video_stream: formulary_stream_convert(
                &formulary_encoding
                    .formulary_encoding_video
                    .formulary_video_stream,
            ),
            waybill_video_size: formulary_encoding
                .formulary_encoding_video
                .formulary_video_size
                .clone(),
            waybill_reactive_sizing: formulary_encoding
                .formulary_encoding_video
                .formulary_video_reactivity,
            waybill_video_fps: formulary_encoding
                .formulary_encoding_video
                .formulary_video_framerate
                .clone(),
            waybill_video_pixel: formulary_encoding
                .formulary_encoding_video
                .formulary_video_pixel
                .clone(),
        },
        waybill_encoding_audio: WaybillEncodingAudio {
            waybill_audio_stream: formulary_stream_convert(
                &formulary_encoding
                    .formulary_encoding_audio
                    .formulary_audio_stream,
            ),
            waybill_audio_sample: formulary_encoding
                .formulary_encoding_audio
                .formulary_audio_sample
                .clone(),
            waybill_audio_channels: formulary_encoding
                .formulary_encoding_audio
                .formulary_audio_channel
                .clone(),
        },
        waybill_encoding_profile: formulary_encoding.formulary_encoding_profile.clone(),
        waybill_encoding_collision: formulary_encoding.formulary_encoding_collision.clone(),
        waybill_encoding_suffix: formulary_encoding.formulary_encoding_suffix.clone(),
    }
}

fn formulary_stream_read(formulary_stream: WaybillEncodingStream) -> FormularyStream {
    FormularyStream {
        formulary_stream_selection: formulary_stream.waybill_stream_selection,
        formulary_stream_mode: formulary_stream.waybill_stream_mode,
        formulary_stream_encoder: formulary_stream.waybill_stream_encoder,
        formulary_stream_rate: formulary_stream.waybill_stream_rate,
        formulary_stream_quality: formulary_stream.waybill_stream_quality,
        formulary_stream_speed: formulary_stream.waybill_stream_speed,
        formulary_stream_option: formulary_stream.waybill_stream_extras,
    }
}

fn formulary_stream_convert(formulary_stream: &FormularyStream) -> WaybillEncodingStream {
    WaybillEncodingStream {
        waybill_stream_selection: formulary_stream.formulary_stream_selection.clone(),
        waybill_stream_mode: formulary_stream.formulary_stream_mode.clone(),
        waybill_stream_encoder: formulary_stream.formulary_stream_encoder.clone(),
        waybill_stream_rate: formulary_stream.formulary_stream_rate.clone(),
        waybill_stream_quality: formulary_stream.formulary_stream_quality.clone(),
        waybill_stream_speed: formulary_stream.formulary_stream_speed.clone(),
        waybill_stream_extras: formulary_stream.formulary_stream_option.clone(),
    }
}
