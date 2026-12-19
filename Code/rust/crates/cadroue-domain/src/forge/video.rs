use alloc::string::String;

use crate::forge::contract::job_process::{JobProcessPicture, JobProcessValue, JobProcessVideo};
use crate::waybill::contract::WaybillItem;

use super::forge_audio::{forge_extras_read, forge_quality_resolve, forge_speed_read};
use super::forge_composition;
use super::{ForgeDisposition, ForgeVideoEvidence};

pub(super) fn forge_video_resolve(
    forge_item: &WaybillItem,
    forge_pass_path: &str,
    forge_pass: i32,
    forge_evidence: &ForgeVideoEvidence,
) -> JobProcessVideo {
    match forge_evidence.forge_video_disposition {
        ForgeDisposition::ForgeExclusion => JobProcessVideo::JobVideoExclusion,
        ForgeDisposition::ForgeCopying => JobProcessVideo::JobVideoCopying,
        ForgeDisposition::ForgeEncoding => JobProcessVideo::JobVideoEncoding(forge_picture_create(
            forge_item,
            forge_pass_path,
            forge_pass,
            forge_evidence,
        )),
    }
}

fn forge_picture_create(
    forge_item: &WaybillItem,
    forge_pass_path: &str,
    forge_pass: i32,
    forge_evidence: &ForgeVideoEvidence,
) -> JobProcessPicture {
    let forge_video = &forge_item.waybill_output.waybill_encoding_video;
    let forge_video_stream = &forge_video.waybill_video_stream;
    let forge_source = &forge_evidence.forge_video_evidence;
    let forge_quality = forge_video_stream.waybill_stream_quality.trim();
    let (forge_option, forge_value) = forge_source
        .outfitter_video_setting
        .as_ref()
        .and_then(|forge_mode| forge_quality_resolve(forge_mode, forge_quality))
        .map_or_else(
            || {
                (
                    None,
                    JobProcessValue::JobValueWord(String::from(forge_quality)),
                )
            },
            |forge_setting| {
                (
                    Some(forge_setting.job_setting_option),
                    forge_setting.job_setting_value,
                )
            },
        );
    let forge_argument = forge_source
        .outfitter_video_setting
        .as_ref()
        .map(|forge_mode| String::from(forge_mode.grammarian_mode_argument.trim()))
        .unwrap_or_default();
    let (forge_adjustments, forge_rate, forge_pixel) =
        forge_composition::forge_adjustment_resolve(forge_item, forge_evidence);
    JobProcessPicture {
        job_picture_encoder: forge_source.outfitter_video_name.clone(),
        job_picture_option: forge_option,
        job_picture_value: forge_value,
        job_picture_argument: forge_argument,
        job_picture_pass: forge_pass,
        job_picture_journal: String::from(forge_pass_path),
        job_picture_speed: forge_speed_read(
            &forge_source.outfitter_video_description,
            &forge_video_stream.waybill_stream_speed,
        ),
        job_picture_extras: forge_extras_read(
            &forge_video_stream.waybill_stream_extras,
            &forge_source.outfitter_video_conflicts,
        ),
        job_picture_adjustments: forge_adjustments,
        job_picture_rate: forge_rate,
        job_picture_pixel: forge_pixel,
    }
}

pub(super) fn forge_size_read(forge_size: &str, forge_size_source: bool) -> Option<(i64, i64)> {
    if forge_size_source {
        return None;
    }
    let mut forge_parts = forge_size
        .split(['x', 'X', '×'])
        .filter(|forge_part| !forge_part.trim().is_empty());
    let forge_width = forge_side_read(forge_parts.next()?)?;
    let forge_height = forge_side_read(forge_parts.next()?)?;
    forge_parts
        .next()
        .is_none()
        .then_some((forge_width, forge_height))
}

fn forge_side_read(forge_side: &str) -> Option<i64> {
    let forge_side = forge_side.trim().parse::<i64>().ok()?;
    (forge_side > 0 && forge_side <= i64::from(i32::MAX)).then_some(forge_side)
}
