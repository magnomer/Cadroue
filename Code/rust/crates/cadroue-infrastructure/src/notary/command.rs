use alloc::{borrow::ToOwned, format, string::String, string::ToString, vec::Vec};

use cadroue_domain::notary::contract::{NOTARY_SECOND_SCALE, NotaryFrameOrder, NotaryRefusal};

use super::reading::NOTARY_STREAM_MAXIMUM;
use super::verdict::{self, NOTARY_OUTPUT_MAXIMUM};
use crate::courier::contract::CourierOrder;

const NOTARY_DEADLINE_MILLISECONDS: u64 = 30_000;
const NOTARY_DIAGNOSTIC_MAXIMUM: usize = 4096;
const NOTARY_SCAN_DEADLINE: u64 = 600_000;
const NOTARY_SPAN_DEADLINE: u64 = 60_000;
pub(super) const NOTARY_SCAN_MAXIMUM: usize = 64 * 1024 * 1024;
const NOTARY_SCAN_MARGIN: f64 = 1.0;

const NOTARY_FIELD_SELECTION: &str = concat!(
    "format=start_time,duration,bit_rate",
    ":stream=index,codec_type,codec_name,time_base,start_pts,start_time,duration_ts,duration,",
    "bit_rate,width,height,sample_aspect_ratio,avg_frame_rate,sample_rate,channels,channel_layout,",
    "pix_fmt,color_range",
    ":stream_disposition=attached_pic",
    ":stream_tags=rotate",
    ":stream_side_data=side_data_type,rotation",
    ":error=code,string",
);

fn notary_arguments_build(notary_items: &[&str]) -> Vec<String> {
    notary_items.iter().copied().map(String::from).collect()
}

fn notary_inputs_check(
    notary_executable_path: &str,
    notary_source_path: &str,
) -> Result<(), NotaryRefusal> {
    if notary_executable_path.trim().is_empty() {
        return Err(verdict::notary_refusal_create(
            NotaryRefusal::NotaryRefusalUnavailability,
            "the composed settings name no probe or encoder executable",
        ));
    }
    if notary_executable_path.contains('\0') {
        return Err(verdict::notary_refusal_create(
            NotaryRefusal::NotaryRefusalUnavailability,
            "the configured executable holds a NUL",
        ));
    }
    if notary_source_path.is_empty() {
        return Err(verdict::notary_refusal_create(
            NotaryRefusal::NotaryRefusalInvocation,
            "the source path is empty",
        ));
    }
    if notary_source_path.contains('\0') {
        return Err(verdict::notary_refusal_create(
            NotaryRefusal::NotaryRefusalInvocation,
            "the source path holds a NUL",
        ));
    }
    Ok(())
}

fn notary_order_create(
    notary_executable_path: &str,
    notary_source_path: &str,
    notary_arguments: Vec<String>,
    notary_deadline: u64,
    notary_output: usize,
    notary_tail: bool,
) -> Result<CourierOrder, NotaryRefusal> {
    notary_inputs_check(notary_executable_path, notary_source_path)?;
    Ok(CourierOrder {
        courier_order_executable: notary_executable_path.to_owned(),
        courier_order_arguments: notary_arguments,
        courier_order_deadline: notary_deadline,
        courier_order_output: notary_output,
        courier_order_diagnostic: NOTARY_DIAGNOSTIC_MAXIMUM,
        courier_order_tail: notary_tail,
    })
}

pub(super) fn notary_order_build(
    notary_executable_path: &str,
    notary_source_path: &str,
) -> Result<CourierOrder, NotaryRefusal> {
    let notary_limit = NOTARY_STREAM_MAXIMUM.to_string();
    let notary_source = format!("file:{notary_source_path}");
    notary_order_create(
        notary_executable_path,
        notary_source_path,
        notary_arguments_build(&[
            "-v",
            "error",
            "-of",
            "json=string_validation=fail",
            "-show_error",
            "-show_format",
            "-show_streams",
            "-max_streams",
            &notary_limit,
            "-protocol_whitelist",
            "file",
            "-show_entries",
            NOTARY_FIELD_SELECTION,
            "-i",
            &notary_source,
        ]),
        NOTARY_DEADLINE_MILLISECONDS,
        NOTARY_OUTPUT_MAXIMUM,
        false,
    )
}

fn notary_seconds_format(notary_nanoseconds: i64) -> f64 {
    notary_nanoseconds.max(0) as f64 * NOTARY_SECOND_SCALE
}

fn notary_span_format(notary_span: (i64, i64), notary_container_origin: i64) -> String {
    let notary_origin =
        notary_seconds_format(notary_container_origin.saturating_add(notary_span.0));
    let notary_limit = notary_seconds_format(notary_container_origin.saturating_add(notary_span.1))
        + NOTARY_SCAN_MARGIN;
    if notary_origin <= 0.0 {
        format!("%{notary_limit:.6}")
    } else {
        format!("{notary_origin:.6}%{notary_limit:.6}")
    }
}

pub(super) fn notary_span_build(
    notary_executable_path: &str,
    notary_source_path: &str,
    notary_span: (i64, i64),
    notary_container_origin: i64,
) -> Result<CourierOrder, NotaryRefusal> {
    let notary_interval = notary_span_format(notary_span, notary_container_origin);
    let notary_source = format!("file:{notary_source_path}");
    notary_order_create(
        notary_executable_path,
        notary_source_path,
        notary_arguments_build(&[
            "-v",
            "error",
            "-select_streams",
            "V:0",
            "-show_packets",
            "-show_format",
            "-read_intervals",
            &notary_interval,
            "-show_entries",
            "packet=pts_time,dts_time,flags:format=start_time",
            "-of",
            "csv",
            "-protocol_whitelist",
            "file",
            "-i",
            &notary_source,
        ]),
        NOTARY_SPAN_DEADLINE,
        NOTARY_SCAN_MAXIMUM,
        true,
    )
}

pub(super) fn notary_damage_build(
    notary_executable_path: &str,
    notary_source_path: &str,
) -> Result<CourierOrder, NotaryRefusal> {
    let notary_source = format!("file:{notary_source_path}");
    notary_order_create(
        notary_executable_path,
        notary_source_path,
        notary_arguments_build(&[
            "-hide_banner",
            "-v",
            "error",
            "-select_streams",
            "V:0",
            "-show_packets",
            "-show_entries",
            "packet=pts_time,dts_time,duration_time,flags",
            "-of",
            "csv=p=0",
            "-protocol_whitelist",
            "file",
            "-i",
            &notary_source,
        ]),
        NOTARY_SCAN_DEADLINE,
        NOTARY_SCAN_MAXIMUM,
        true,
    )
}

pub(super) fn notary_frame_build(notary_frame_order: &NotaryFrameOrder<'_>) -> Option<Vec<String>> {
    notary_inputs_check(
        notary_frame_order.notary_frame_encoder,
        notary_frame_order.notary_frame_source,
    )
    .ok()?;
    let notary_frame_cursor = notary_frame_order.notary_frame_cursor;
    if !notary_frame_cursor.is_finite() || notary_frame_cursor < 0.0 {
        return None;
    }
    let notary_frame_cursor = notary_frame_cursor + 0.0;
    let notary_frame_graph = match notary_frame_order.notary_frame_region {
        Some((notary_frame_abscissa, notary_frame_ordinate))
            if (0.0..1.0).contains(&notary_frame_abscissa)
                && (0.0..1.0).contains(&notary_frame_ordinate) =>
        {
            let (notary_inset, notary_width) = notary_region_format(notary_frame_abscissa, "iw");
            let (notary_top, notary_height) = notary_region_format(notary_frame_ordinate, "ih");
            format!(
                "format=rgba,crop=w='{notary_width}':h='{notary_height}':\
                 x='{notary_inset}':y='{notary_top}':exact=1",
            )
        }
        Some(_) => return None,
        None => String::from("format=rgba"),
    };
    let notary_cursor = format!("{notary_frame_cursor:.6}");
    let notary_source = format!("file:{}", notary_frame_order.notary_frame_source);
    Some(notary_arguments_build(&[
        "-nostdin",
        "-hide_banner",
        "-loglevel",
        "error",
        "-ss",
        &notary_cursor,
        "-protocol_whitelist",
        "file",
        "-i",
        &notary_source,
        "-map",
        "0:v:0",
        "-frames:v",
        "1",
        "-vf",
        &notary_frame_graph,
        "-c:v",
        "rawvideo",
        "-pix_fmt",
        "rgba",
        "-threads",
        "1",
        "-f",
        "rawvideo",
        "pipe:1",
    ]))
}

fn notary_region_format(notary_coordinate: f64, notary_extent: &str) -> (String, String) {
    let notary_region_origin = format!("max(0,trunc({notary_coordinate:.9}*{notary_extent})-5)");
    let notary_region_span = format!(
        "min({notary_extent},trunc({notary_coordinate:.9}*{notary_extent})+6)\
         -{notary_region_origin}"
    );
    (notary_region_origin, notary_region_span)
}
