use alloc::{string::String, vec::Vec};

use cadroue_application::marshal::contract::MarshalToken;

use super::contract::{
    SeismographLane, SeismographNotice, SeismographSource, SeismographStatus, SeismographView,
};
use super::course;

pub(super) struct SeismographTrack {
    pub(super) seismograph_track_serial: u64,
    pub(super) seismograph_track_status: SeismographStatus,
    pub(super) seismograph_track_source: Option<SeismographSource>,
    pub(super) seismograph_track_graph: Option<String>,
    pub(super) seismograph_track_peaks: Vec<u8>,
    pub(super) seismograph_track_work: Option<MarshalToken>,
}

pub(super) struct SeismographTab {
    pub(super) seismograph_tab_counter: u64,
    pub(super) seismograph_tab_stamp: u64,
    pub(super) seismograph_tab_flag: Option<bool>,
    pub(super) seismograph_tab_origin: SeismographTrack,
    pub(super) seismograph_treated_track: SeismographTrack,
}

pub(super) struct SeismographOrder {
    pub(super) seismograph_order_path: String,
    pub(super) seismograph_order_duration: u64,
    pub(super) seismograph_order_graph: Option<String>,
}

pub(super) struct SeismographPlan {
    pub(super) seismograph_plan_work: Option<MarshalToken>,
    pub(super) seismograph_plan_order: Option<(u64, SeismographOrder)>,
    pub(super) seismograph_plan_notice: SeismographNotice,
}

fn seismograph_track_create() -> SeismographTrack {
    SeismographTrack {
        seismograph_track_serial: 0,
        seismograph_track_status: SeismographStatus::SeismographEmptyStatus,
        seismograph_track_source: None,
        seismograph_track_graph: None,
        seismograph_track_peaks: Vec::new(),
        seismograph_track_work: None,
    }
}

pub(super) fn seismograph_tab_create() -> SeismographTab {
    SeismographTab {
        seismograph_tab_counter: 0,
        seismograph_tab_stamp: 0,
        seismograph_tab_flag: Some(false),
        seismograph_tab_origin: seismograph_track_create(),
        seismograph_treated_track: seismograph_track_create(),
    }
}

pub(super) fn seismograph_track_read(
    seismograph_entry: &SeismographTab,
    seismograph_lane: SeismographLane,
) -> &SeismographTrack {
    match seismograph_lane {
        SeismographLane::SeismographSourceLane => &seismograph_entry.seismograph_tab_origin,
        SeismographLane::SeismographTreatedLane => &seismograph_entry.seismograph_treated_track,
    }
}

pub(super) fn seismograph_track_seek(
    seismograph_entry: &mut SeismographTab,
    seismograph_lane: SeismographLane,
) -> &mut SeismographTrack {
    match seismograph_lane {
        SeismographLane::SeismographSourceLane => &mut seismograph_entry.seismograph_tab_origin,
        SeismographLane::SeismographTreatedLane => &mut seismograph_entry.seismograph_treated_track,
    }
}

pub(super) fn seismograph_view_read(
    seismograph_entry: &SeismographTab,
    seismograph_lane: SeismographLane,
    seismograph_origin: u128,
    seismograph_limit: u128,
    seismograph_columns: u32,
) -> SeismographView {
    if seismograph_lane == SeismographLane::SeismographSourceLane {
        return seismograph_view_build(
            &seismograph_entry.seismograph_tab_origin,
            seismograph_origin,
            seismograph_limit,
            seismograph_columns,
        );
    }
    let seismograph_treated_track = &seismograph_entry.seismograph_treated_track;
    if seismograph_treated_track.seismograph_track_status
        == SeismographStatus::SeismographAbsentStatus
    {
        return SeismographView {
            seismograph_view_status: SeismographStatus::SeismographAbsentStatus,
            seismograph_view_levels: Vec::new(),
        };
    }
    let seismograph_track = if seismograph_treated_track.seismograph_track_graph.is_none()
        && seismograph_treated_track.seismograph_track_work.is_none()
    {
        &seismograph_entry.seismograph_tab_origin
    } else {
        seismograph_treated_track
    };
    seismograph_view_build(
        seismograph_track,
        seismograph_origin,
        seismograph_limit,
        seismograph_columns,
    )
}

fn seismograph_view_build(
    seismograph_track: &SeismographTrack,
    seismograph_origin: u128,
    seismograph_limit: u128,
    seismograph_columns: u32,
) -> SeismographView {
    let seismograph_levels = if matches!(
        seismograph_track.seismograph_track_status,
        SeismographStatus::SeismographReadyStatus | SeismographStatus::SeismographUpdatingStatus
    ) && !seismograph_track.seismograph_track_peaks.is_empty()
    {
        course::seismograph_range_read(
            &seismograph_track.seismograph_track_peaks,
            seismograph_origin,
            seismograph_limit,
            seismograph_columns,
        )
    } else {
        Vec::new()
    };
    SeismographView {
        seismograph_view_status: seismograph_track.seismograph_track_status,
        seismograph_view_levels: seismograph_levels,
    }
}

fn seismograph_plan_build(
    seismograph_entry: &mut SeismographTab,
    seismograph_plan_work: Option<MarshalToken>,
    seismograph_plan_order: Option<(u64, SeismographOrder)>,
) -> SeismographPlan {
    SeismographPlan {
        seismograph_plan_work,
        seismograph_plan_order,
        seismograph_plan_notice: course::seismograph_notice_create(
            &mut seismograph_entry.seismograph_tab_stamp,
        ),
    }
}

pub(super) fn seismograph_lane_prepare(
    seismograph_entry: &mut SeismographTab,
    seismograph_lane: SeismographLane,
    seismograph_source: SeismographSource,
    seismograph_graph: Option<String>,
) -> SeismographPlan {
    let Some(seismograph_milliseconds) = course::seismograph_source_check(&seismograph_source)
    else {
        let seismograph_work = seismograph_track_seek(seismograph_entry, seismograph_lane)
            .seismograph_track_work
            .take();
        course::seismograph_track_clear(
            seismograph_entry,
            seismograph_lane,
            SeismographStatus::SeismographAbsentStatus,
        );
        return seismograph_plan_build(seismograph_entry, seismograph_work, None);
    };
    let seismograph_graph = if seismograph_lane == SeismographLane::SeismographTreatedLane {
        let seismograph_graph =
            seismograph_graph.filter(|seismograph_graph| !seismograph_graph.is_empty());
        if seismograph_graph.is_none() {
            let seismograph_work = seismograph_entry
                .seismograph_treated_track
                .seismograph_track_work
                .take();
            course::seismograph_track_clear(
                seismograph_entry,
                SeismographLane::SeismographTreatedLane,
                SeismographStatus::SeismographEmptyStatus,
            );
            seismograph_entry
                .seismograph_treated_track
                .seismograph_track_source = Some(seismograph_source);
            return seismograph_plan_build(seismograph_entry, seismograph_work, None);
        }
        seismograph_graph
    } else {
        None
    };
    if course::seismograph_reuse_check(
        seismograph_track_read(seismograph_entry, seismograph_lane),
        &seismograph_source,
        seismograph_graph.as_deref(),
    ) {
        return seismograph_plan_build(seismograph_entry, None, None);
    }
    let seismograph_work = seismograph_track_seek(seismograph_entry, seismograph_lane)
        .seismograph_track_work
        .take();
    if seismograph_lane == SeismographLane::SeismographTreatedLane {
        let seismograph_flag = seismograph_entry
            .seismograph_treated_track
            .seismograph_track_source
            .as_ref()
            == Some(&seismograph_source)
            && !seismograph_entry
                .seismograph_treated_track
                .seismograph_track_peaks
                .is_empty();
        if !seismograph_flag {
            if seismograph_entry
                .seismograph_tab_origin
                .seismograph_track_source
                .as_ref()
                == Some(&seismograph_source)
                && !seismograph_entry
                    .seismograph_tab_origin
                    .seismograph_track_peaks
                    .is_empty()
            {
                seismograph_entry
                    .seismograph_treated_track
                    .seismograph_track_peaks = seismograph_entry
                    .seismograph_tab_origin
                    .seismograph_track_peaks
                    .clone();
            } else {
                seismograph_entry
                    .seismograph_treated_track
                    .seismograph_track_peaks
                    .clear();
            }
        }
        let seismograph_status = if seismograph_entry
            .seismograph_treated_track
            .seismograph_track_peaks
            .is_empty()
        {
            SeismographStatus::SeismographLoadingStatus
        } else {
            SeismographStatus::SeismographUpdatingStatus
        };
        course::seismograph_track_reset(
            seismograph_entry,
            SeismographLane::SeismographTreatedLane,
            seismograph_status,
        );
    } else {
        course::seismograph_track_clear(
            seismograph_entry,
            SeismographLane::SeismographSourceLane,
            SeismographStatus::SeismographLoadingStatus,
        );
    }
    let seismograph_path = seismograph_source.seismograph_source_path.clone();
    let seismograph_track = seismograph_track_seek(seismograph_entry, seismograph_lane);
    seismograph_track.seismograph_track_source = Some(seismograph_source);
    seismograph_track.seismograph_track_graph = seismograph_graph.clone();
    let seismograph_serial = seismograph_track.seismograph_track_serial;
    let seismograph_order = SeismographOrder {
        seismograph_order_path: seismograph_path,
        seismograph_order_duration: seismograph_milliseconds,
        seismograph_order_graph: seismograph_graph,
    };
    seismograph_plan_build(
        seismograph_entry,
        seismograph_work,
        Some((seismograph_serial, seismograph_order)),
    )
}

pub(super) fn seismograph_work_attach(
    seismograph_entry: &mut SeismographTab,
    seismograph_lane: SeismographLane,
    seismograph_work: Option<MarshalToken>,
) {
    let seismograph_track = seismograph_track_seek(seismograph_entry, seismograph_lane);
    seismograph_track.seismograph_track_work = seismograph_work;
    if seismograph_track.seismograph_track_work.is_none() {
        seismograph_track.seismograph_track_status =
            if seismograph_track.seismograph_track_peaks.is_empty() {
                SeismographStatus::SeismographAbsentStatus
            } else {
                SeismographStatus::SeismographReadyStatus
            };
    }
}

pub(super) fn seismograph_tab_reset(
    seismograph_entry: &mut SeismographTab,
) -> (Vec<MarshalToken>, Vec<SeismographNotice>) {
    let seismograph_works = course::seismograph_works_remove(seismograph_entry);
    let mut seismograph_notices = Vec::with_capacity(2);
    for seismograph_lane in [
        SeismographLane::SeismographSourceLane,
        SeismographLane::SeismographTreatedLane,
    ] {
        course::seismograph_track_clear(
            seismograph_entry,
            seismograph_lane,
            SeismographStatus::SeismographEmptyStatus,
        );
        seismograph_notices.push(course::seismograph_notice_create(
            &mut seismograph_entry.seismograph_tab_stamp,
        ));
    }
    (seismograph_works, seismograph_notices)
}
