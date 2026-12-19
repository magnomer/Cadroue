use alloc::{format, string::String, vec::Vec};

use cadroue_application::marshal::contract::MarshalToken;

use super::contract::{
    SeismographLane, SeismographNotice, SeismographRefusal, SeismographReport, SeismographSource,
    SeismographStatus,
};
use super::plan::{self, SeismographTab, SeismographTrack};

const SEISMOGRAPH_BUCKET_MILLISECONDS: u64 = 10;
const SEISMOGRAPH_BUCKET_MAXIMUM: u64 = 4_000_000;
const SEISMOGRAPH_NANOSECONDS: u128 = 1_000_000;
const SEISMOGRAPH_BUCKET_NANOSECONDS: u128 = 10_000_000;

pub(super) struct SeismographTrace {
    pub(super) seismograph_trace_severity: u8,
    pub(super) seismograph_trace_summary: String,
    pub(super) seismograph_trace_detail: Option<String>,
}

pub(super) fn seismograph_source_check(seismograph_source: &SeismographSource) -> Option<u64> {
    if !seismograph_source.seismograph_source_audio
        || seismograph_source.seismograph_source_path.trim().is_empty()
    {
        return None;
    }
    let seismograph_milliseconds = u64::try_from(
        seismograph_source
            .seismograph_source_duration
            .checked_div(SEISMOGRAPH_NANOSECONDS)?,
    )
    .ok()?;
    if seismograph_milliseconds == 0 {
        return None;
    }
    let seismograph_buckets = seismograph_milliseconds.div_ceil(SEISMOGRAPH_BUCKET_MILLISECONDS);
    if seismograph_buckets == 0 || seismograph_buckets > SEISMOGRAPH_BUCKET_MAXIMUM {
        return None;
    }
    Some(seismograph_milliseconds)
}

pub(super) fn seismograph_reuse_check(
    seismograph_track: &SeismographTrack,
    seismograph_source: &SeismographSource,
    seismograph_graph: Option<&str>,
) -> bool {
    matches!(
        seismograph_track.seismograph_track_status,
        SeismographStatus::SeismographReadyStatus
            | SeismographStatus::SeismographLoadingStatus
            | SeismographStatus::SeismographUpdatingStatus
    ) && seismograph_track.seismograph_track_source.as_ref() == Some(seismograph_source)
        && seismograph_track.seismograph_track_graph.as_deref() == seismograph_graph
}

pub(super) fn seismograph_range_read(
    seismograph_peaks: &[u8],
    seismograph_origin: u128,
    seismograph_limit: u128,
    seismograph_columns: u32,
) -> Vec<u16> {
    if seismograph_limit == seismograph_origin {
        return Vec::new();
    }
    let seismograph_span = seismograph_limit - seismograph_origin;
    let seismograph_count = u128::from(seismograph_columns);
    let seismograph_length = seismograph_peaks.len();
    let mut seismograph_levels = Vec::with_capacity(seismograph_columns as usize);
    for seismograph_index in 0..seismograph_count {
        let seismograph_origin_offset = seismograph_origin
            + seismograph_span
                .saturating_mul(seismograph_index)
                .checked_div(seismograph_count)
                .unwrap_or(0);
        let seismograph_limit_offset = seismograph_origin
            + seismograph_span
                .saturating_mul(seismograph_index + 1)
                .checked_div(seismograph_count)
                .unwrap_or(0);
        let seismograph_origin_bucket = usize::try_from(
            seismograph_origin_offset
                .checked_div(SEISMOGRAPH_BUCKET_NANOSECONDS)
                .unwrap_or(0),
        )
        .unwrap_or(seismograph_length)
        .min(seismograph_length);
        let seismograph_limit_bucket = usize::try_from(
            seismograph_limit_offset
                .saturating_add(SEISMOGRAPH_BUCKET_NANOSECONDS - 1)
                .checked_div(SEISMOGRAPH_BUCKET_NANOSECONDS)
                .unwrap_or(0),
        )
        .unwrap_or(seismograph_length)
        .min(seismograph_length)
        .max(
            seismograph_origin_bucket
                .saturating_add(1)
                .min(seismograph_length),
        );
        let seismograph_peak = seismograph_peaks
            .get(seismograph_origin_bucket..seismograph_limit_bucket)
            .unwrap_or(&[])
            .iter()
            .copied()
            .max()
            .unwrap_or(0);
        seismograph_levels.push(u16::from(seismograph_peak) * 257);
    }
    seismograph_levels
}

pub(super) fn seismograph_track_clear(
    seismograph_entry: &mut SeismographTab,
    seismograph_lane: SeismographLane,
    seismograph_status: SeismographStatus,
) {
    seismograph_track_reset(seismograph_entry, seismograph_lane, seismograph_status);
    plan::seismograph_track_seek(seismograph_entry, seismograph_lane)
        .seismograph_track_peaks
        .clear();
}

pub(super) fn seismograph_track_reset(
    seismograph_entry: &mut SeismographTab,
    seismograph_lane: SeismographLane,
    seismograph_status: SeismographStatus,
) {
    seismograph_entry.seismograph_tab_counter =
        seismograph_entry.seismograph_tab_counter.saturating_add(1);
    let seismograph_serial = seismograph_entry.seismograph_tab_counter;
    let seismograph_track = plan::seismograph_track_seek(seismograph_entry, seismograph_lane);
    seismograph_track.seismograph_track_serial = seismograph_serial;
    seismograph_track.seismograph_track_status = seismograph_status;
    seismograph_track.seismograph_track_source = None;
    seismograph_track.seismograph_track_graph = None;
}

pub(super) fn seismograph_notice_create(seismograph_stamp: &mut u64) -> SeismographNotice {
    *seismograph_stamp = seismograph_stamp.saturating_add(1);
    SeismographNotice
}

pub(super) fn seismograph_works_remove(
    seismograph_entry: &mut SeismographTab,
) -> Vec<MarshalToken> {
    [
        seismograph_entry
            .seismograph_tab_origin
            .seismograph_track_work
            .take(),
        seismograph_entry
            .seismograph_treated_track
            .seismograph_track_work
            .take(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

pub(super) fn seismograph_lane_find(
    seismograph_entry: &SeismographTab,
    seismograph_serial: u64,
) -> Option<SeismographLane> {
    if seismograph_entry
        .seismograph_tab_origin
        .seismograph_track_serial
        == seismograph_serial
    {
        Some(SeismographLane::SeismographSourceLane)
    } else if seismograph_entry
        .seismograph_treated_track
        .seismograph_track_serial
        == seismograph_serial
    {
        Some(SeismographLane::SeismographTreatedLane)
    } else {
        None
    }
}

pub(super) fn seismograph_path_read(
    seismograph_entry: &SeismographTab,
    seismograph_lane: SeismographLane,
) -> Option<&str> {
    plan::seismograph_track_read(seismograph_entry, seismograph_lane)
        .seismograph_track_source
        .as_ref()
        .map(|seismograph_source| seismograph_source.seismograph_source_path.as_str())
}

pub(super) fn seismograph_caution_format(
    seismograph_summary: &str,
    seismograph_detail: String,
) -> SeismographTrace {
    SeismographTrace {
        seismograph_trace_severity: 2,
        seismograph_trace_summary: String::from(seismograph_summary),
        seismograph_trace_detail: Some(seismograph_detail),
    }
}

fn seismograph_peaks_apply(
    seismograph_track: &mut SeismographTrack,
    seismograph_lane: SeismographLane,
    seismograph_name: &str,
    seismograph_peaks: Vec<u8>,
    seismograph_milliseconds: Option<u64>,
    seismograph_save_failure: Option<String>,
    seismograph_traces: &mut Vec<SeismographTrace>,
) {
    let seismograph_buckets = seismograph_peaks.len();
    seismograph_track.seismograph_track_peaks = seismograph_peaks;
    seismograph_track.seismograph_track_status = SeismographStatus::SeismographReadyStatus;
    if let Some(seismograph_detail) = seismograph_save_failure {
        seismograph_traces.push(seismograph_caution_format(
            "Source waveform cache write failed.",
            seismograph_detail,
        ));
    }
    let seismograph_detail = match seismograph_milliseconds {
        Some(seismograph_duration) => format!(
            "{seismograph_name} ({seismograph_buckets} buckets in {seismograph_duration} ms)"
        ),
        None => format!("{seismograph_name} ({seismograph_buckets} buckets from cache)"),
    };
    let seismograph_summary = match seismograph_lane {
        SeismographLane::SeismographSourceLane => "Source waveform ready.",
        SeismographLane::SeismographTreatedLane => "Processed waveform ready.",
    };
    seismograph_traces.push(SeismographTrace {
        seismograph_trace_severity: 1,
        seismograph_trace_summary: String::from(seismograph_summary),
        seismograph_trace_detail: Some(seismograph_detail),
    });
}

pub(super) fn seismograph_notice_apply(
    seismograph_entry: &mut SeismographTab,
    seismograph_lane: SeismographLane,
    seismograph_name: &str,
    seismograph_report: SeismographReport,
) -> (Vec<SeismographTrace>, Vec<SeismographNotice>) {
    let seismograph_track = plan::seismograph_track_seek(seismograph_entry, seismograph_lane);
    seismograph_track.seismograph_track_work = None;
    let mut seismograph_traces = Vec::new();
    match seismograph_report {
        SeismographReport::SeismographStoredNotice {
            seismograph_notice_peaks,
        } => seismograph_peaks_apply(
            seismograph_track,
            seismograph_lane,
            seismograph_name,
            seismograph_notice_peaks,
            None,
            None,
            &mut seismograph_traces,
        ),
        SeismographReport::SeismographScanNotice {
            seismograph_notice_reply: Ok(seismograph_reading),
            seismograph_save_failure,
        } => seismograph_peaks_apply(
            seismograph_track,
            seismograph_lane,
            seismograph_name,
            seismograph_reading.seismograph_reading_peaks,
            Some(seismograph_reading.seismograph_reading_milliseconds),
            seismograph_save_failure,
            &mut seismograph_traces,
        ),
        SeismographReport::SeismographScanNotice {
            seismograph_notice_reply: Err(SeismographRefusal::SeismographRefusalCancellation),
            ..
        } => {
            seismograph_track.seismograph_track_status =
                if seismograph_track.seismograph_track_peaks.is_empty() {
                    SeismographStatus::SeismographEmptyStatus
                } else {
                    SeismographStatus::SeismographReadyStatus
                };
        }
        SeismographReport::SeismographScanNotice {
            seismograph_notice_reply:
                Err(
                    SeismographRefusal::SeismographRefusalRange(seismograph_detail)
                    | SeismographRefusal::SeismographRefusalFailure(seismograph_detail),
                ),
            ..
        } => {
            seismograph_track.seismograph_track_peaks.clear();
            seismograph_track.seismograph_track_status = SeismographStatus::SeismographAbsentStatus;
            let seismograph_summary = match seismograph_lane {
                SeismographLane::SeismographSourceLane => "Source waveform scan failed.",
                SeismographLane::SeismographTreatedLane => "Processed waveform scan failed.",
            };
            seismograph_traces.push(seismograph_caution_format(
                seismograph_summary,
                format!("{seismograph_name}: {seismograph_detail}"),
            ));
        }
    }
    let mut seismograph_notices = alloc::vec![seismograph_notice_create(
        &mut seismograph_entry.seismograph_tab_stamp,
    )];
    if seismograph_lane == SeismographLane::SeismographSourceLane
        && seismograph_entry
            .seismograph_treated_track
            .seismograph_track_graph
            .is_none()
        && seismograph_entry
            .seismograph_treated_track
            .seismograph_track_work
            .is_none()
        && seismograph_entry
            .seismograph_treated_track
            .seismograph_track_status
            != SeismographStatus::SeismographAbsentStatus
    {
        seismograph_notices.push(seismograph_notice_create(
            &mut seismograph_entry.seismograph_tab_stamp,
        ));
    }
    (seismograph_traces, seismograph_notices)
}
