pub mod contract;
mod course;
mod plan;

use alloc::{collections::BTreeMap, string::String, sync::Arc, vec::Vec};

use cadroue_application::marshal::contract::{MarshalAnswer, MarshalToken, MarshalWake};
use cadroue_application::preference::contract::PreferenceContract as PreferenceSource;
use cadroue_application::seismograph::contract as seismograph_source;
use cadroue_application::seismograph::contract::SeismographContract as SeismographUnit;
use cadroue_application::supply::ApplicationSupply;

use crate::footage::contract::{FootageObservation, FootagePresence};

use self::contract::{
    SeismographContract, SeismographLane, SeismographNotice, SeismographReading,
    SeismographRefusal, SeismographReport, SeismographSource, SeismographStatus, SeismographView,
    SeismographWake,
};
use self::course::SeismographTrace;
use self::plan::{SeismographOrder, SeismographTab};

const SEISMOGRAPH_DRAIN_TIMEOUT: u64 = 5_000;

pub struct SeismographSession {
    seismograph_supply: Arc<ApplicationSupply>,
    seismograph_wake: Option<SeismographWake>,
    seismograph_tabs: BTreeMap<[u8; 16], SeismographTab>,
}

#[must_use]
pub struct SeismographDrain {
    seismograph_drain_supply: Arc<ApplicationSupply>,
    seismograph_drain_tokens: Vec<MarshalToken>,
}

pub struct SeismographEntrance;

impl SeismographEntrance {
    pub fn seismograph_create(
        &self,
        seismograph_supply: Arc<ApplicationSupply>,
        seismograph_wake: Option<SeismographWake>,
    ) -> SeismographSession {
        SeismographSession {
            seismograph_supply,
            seismograph_wake,
            seismograph_tabs: BTreeMap::new(),
        }
    }

    pub fn seismograph_finish(
        &self,
        seismograph_session: &mut SeismographSession,
        seismograph_tab: [u8; 16],
        seismograph_serial: u64,
        seismograph_report: SeismographReport,
    ) -> Vec<SeismographNotice> {
        let seismograph_supply = seismograph_session.seismograph_supply.as_ref();
        let Some(seismograph_entry) = seismograph_session
            .seismograph_tabs
            .get_mut(&seismograph_tab)
        else {
            return Vec::new();
        };
        let Some(seismograph_lane) =
            course::seismograph_lane_find(seismograph_entry, seismograph_serial)
        else {
            return Vec::new();
        };
        let seismograph_name = course::seismograph_path_read(seismograph_entry, seismograph_lane)
            .map(|seismograph_path| {
                SeismographUnit::seismograph_leaf_read(
                    &seismograph_supply.seismograph_entrance,
                    seismograph_path,
                )
            })
            .filter(|seismograph_leaf| !seismograph_leaf.is_empty())
            .unwrap_or_else(|| String::from("source"));
        let (seismograph_traces, seismograph_notices) = course::seismograph_notice_apply(
            seismograph_entry,
            seismograph_lane,
            &seismograph_name,
            seismograph_report,
        );
        for seismograph_trace in seismograph_traces {
            seismograph_trace_write(seismograph_supply, seismograph_trace);
        }
        seismograph_notices
    }
}

fn seismograph_trace_write(
    seismograph_supply: &ApplicationSupply,
    seismograph_trace: SeismographTrace,
) {
    let seismograph_severity = match seismograph_trace.seismograph_trace_severity {
        0 | 1 => seismograph_source::SeismographSeverity::SeismographSeverityInfo,
        2 => seismograph_source::SeismographSeverity::SeismographSeverityCaution,
        _ => seismograph_source::SeismographSeverity::SeismographSeverityFault,
    };
    SeismographUnit::seismograph_notice_record(
        &seismograph_supply.seismograph_entrance,
        seismograph_severity,
        &seismograph_trace.seismograph_trace_summary,
        seismograph_trace.seismograph_trace_detail.as_deref(),
    );
}

fn seismograph_work_cancel(
    seismograph_supply: &ApplicationSupply,
    seismograph_token: Option<MarshalToken>,
) {
    if let Some(seismograph_token) = seismograph_token {
        let _ = SeismographUnit::seismograph_work_cancel(
            &seismograph_supply.seismograph_entrance,
            seismograph_token,
        );
        let _ = SeismographUnit::seismograph_work_clear(
            &seismograph_supply.seismograph_entrance,
            seismograph_token,
        );
    }
}

fn seismograph_notice_convert(
    seismograph_answer: MarshalAnswer<seismograph_source::SeismographReport>,
) -> SeismographReport {
    match seismograph_answer {
        MarshalAnswer::MarshalAnswerCancellation => SeismographReport::SeismographScanNotice {
            seismograph_notice_reply: Err(SeismographRefusal::SeismographRefusalCancellation),
            seismograph_save_failure: None,
        },
        MarshalAnswer::MarshalAnswerPanic => SeismographReport::SeismographScanNotice {
            seismograph_notice_reply: Err(SeismographRefusal::SeismographRefusalFailure(
                String::from("Waveform worker panicked."),
            )),
            seismograph_save_failure: None,
        },
        MarshalAnswer::MarshalAnswerValue(
            seismograph_source::SeismographReport::SeismographStoredNotice {
                seismograph_notice_peaks,
            },
        ) => SeismographReport::SeismographStoredNotice {
            seismograph_notice_peaks,
        },
        MarshalAnswer::MarshalAnswerValue(
            seismograph_source::SeismographReport::SeismographScanNotice {
                seismograph_notice_reply,
                seismograph_save_failure,
            },
        ) => SeismographReport::SeismographScanNotice {
            seismograph_notice_reply: seismograph_notice_reply
                .map(|seismograph_reading| SeismographReading {
                    seismograph_reading_peaks: seismograph_reading.seismograph_reading_peak,
                    seismograph_reading_milliseconds: seismograph_reading
                        .seismograph_reading_duration,
                })
                .map_err(|seismograph_refusal| match seismograph_refusal {
                    seismograph_source::SeismographRefusal::SeismographRefusalCancellation => {
                        SeismographRefusal::SeismographRefusalCancellation
                    }
                    seismograph_source::SeismographRefusal::SeismographRefusalRange(
                        seismograph_detail,
                    ) => SeismographRefusal::SeismographRefusalRange(seismograph_detail),
                    seismograph_source::SeismographRefusal::SeismographRefusalFailure(
                        seismograph_detail,
                    ) => SeismographRefusal::SeismographRefusalFailure(seismograph_detail),
                }),
            seismograph_save_failure,
        },
    }
}

fn seismograph_order_run(
    seismograph_supply: &ApplicationSupply,
    seismograph_wake: Option<&SeismographWake>,
    seismograph_tab: [u8; 16],
    seismograph_serial: u64,
    seismograph_order: SeismographOrder,
) -> Option<MarshalToken> {
    let (seismograph_order_folder, seismograph_order_level) =
        PreferenceSource::preference_store_read(&seismograph_supply.preference_entrance)
            .map(|(seismograph_version, _)| {
                (
                    seismograph_version
                        .preference_snapshot
                        .preference_media_folder,
                    seismograph_version
                        .preference_snapshot
                        .preference_wave_level,
                )
            })
            .unwrap_or_default();
    let seismograph_unit_order = seismograph_source::SeismographOrder {
        seismograph_order_path: seismograph_order.seismograph_order_path,
        seismograph_order_duration: seismograph_order.seismograph_order_duration,
        seismograph_order_graph: seismograph_order.seismograph_order_graph,
        seismograph_order_folder,
        seismograph_order_level,
    };
    let seismograph_task_wake = seismograph_wake.map(|seismograph_wake| {
        let seismograph_wake = Arc::clone(seismograph_wake);
        Arc::new(move |_seismograph_token, seismograph_answer| {
            seismograph_wake(
                seismograph_tab,
                seismograph_serial,
                seismograph_notice_convert(seismograph_answer),
            );
        }) as MarshalWake<seismograph_source::SeismographReport>
    });
    match SeismographUnit::seismograph_work_start(
        &seismograph_supply.seismograph_entrance,
        seismograph_unit_order,
        seismograph_task_wake,
    ) {
        Ok(seismograph_token) => Some(seismograph_token),
        Err(seismograph_detail) => {
            seismograph_trace_write(
                seismograph_supply,
                course::seismograph_caution_format(
                    "Source waveform dispatch failed.",
                    seismograph_detail,
                ),
            );
            None
        }
    }
}

impl SeismographContract for SeismographEntrance {
    fn seismograph_source_build(
        &self,
        seismograph_path: String,
        footage_observation: &FootageObservation,
    ) -> SeismographSource {
        SeismographSource {
            seismograph_source_path: seismograph_path,
            seismograph_source_duration: footage_observation
                .footage_observation_duration
                .unwrap_or(0),
            seismograph_source_audio: footage_observation.footage_observation_audio
                == FootagePresence::FootagePresenceExistence,
        }
    }

    fn seismograph_start(
        &self,
        seismograph_session: &mut SeismographSession,
        seismograph_tab: [u8; 16],
        seismograph_lane: SeismographLane,
        seismograph_source: SeismographSource,
        seismograph_graph: Option<String>,
    ) -> Option<SeismographNotice> {
        let seismograph_supply = seismograph_session.seismograph_supply.as_ref();
        let seismograph_wake = seismograph_session.seismograph_wake.as_ref();
        let seismograph_entry = seismograph_session
            .seismograph_tabs
            .entry(seismograph_tab)
            .or_insert_with(plan::seismograph_tab_create);
        let seismograph_plan = plan::seismograph_lane_prepare(
            seismograph_entry,
            seismograph_lane,
            seismograph_source,
            seismograph_graph,
        );
        seismograph_work_cancel(seismograph_supply, seismograph_plan.seismograph_plan_work);
        if let Some((seismograph_serial, seismograph_order)) =
            seismograph_plan.seismograph_plan_order
        {
            let seismograph_work = seismograph_order_run(
                seismograph_supply,
                seismograph_wake,
                seismograph_tab,
                seismograph_serial,
                seismograph_order,
            );
            plan::seismograph_work_attach(seismograph_entry, seismograph_lane, seismograph_work);
        }
        Some(seismograph_plan.seismograph_plan_notice)
    }

    fn seismograph_read(
        &self,
        seismograph_session: &SeismographSession,
        seismograph_tab: [u8; 16],
        seismograph_lane: SeismographLane,
        seismograph_origin: u128,
        seismograph_limit: u128,
        seismograph_columns: u32,
    ) -> SeismographView {
        let Some(seismograph_entry) = seismograph_session.seismograph_tabs.get(&seismograph_tab)
        else {
            return SeismographView {
                seismograph_view_status: SeismographStatus::SeismographEmptyStatus,
                seismograph_view_levels: Vec::new(),
            };
        };
        plan::seismograph_view_read(
            seismograph_entry,
            seismograph_lane,
            seismograph_origin,
            seismograph_limit,
            seismograph_columns,
        )
    }

    fn seismograph_tab_reset(
        &self,
        seismograph_session: &mut SeismographSession,
        seismograph_tab: [u8; 16],
    ) -> Vec<SeismographNotice> {
        let seismograph_supply = seismograph_session.seismograph_supply.as_ref();
        let Some(seismograph_entry) = seismograph_session
            .seismograph_tabs
            .get_mut(&seismograph_tab)
        else {
            return Vec::new();
        };
        let (seismograph_works, seismograph_notices) =
            plan::seismograph_tab_reset(seismograph_entry);
        for seismograph_token in seismograph_works {
            seismograph_work_cancel(seismograph_supply, Some(seismograph_token));
        }
        seismograph_notices
    }

    fn seismograph_tab_remove(
        &self,
        seismograph_session: &mut SeismographSession,
        seismograph_tab: [u8; 16],
    ) {
        let seismograph_supply = seismograph_session.seismograph_supply.as_ref();
        if let Some(mut seismograph_entry) = seismograph_session
            .seismograph_tabs
            .remove(&seismograph_tab)
        {
            for seismograph_token in course::seismograph_works_remove(&mut seismograph_entry) {
                seismograph_work_cancel(seismograph_supply, Some(seismograph_token));
            }
        }
    }

    fn seismograph_toggle_read(
        &self,
        seismograph_session: &SeismographSession,
        seismograph_tab: [u8; 16],
    ) -> Option<bool> {
        seismograph_session
            .seismograph_tabs
            .get(&seismograph_tab)
            .and_then(|seismograph_entry| seismograph_entry.seismograph_tab_flag)
    }

    fn seismograph_toggle_set(
        &self,
        seismograph_session: &mut SeismographSession,
        seismograph_tab: [u8; 16],
        seismograph_flag: bool,
    ) {
        seismograph_session
            .seismograph_tabs
            .entry(seismograph_tab)
            .or_insert_with(plan::seismograph_tab_create)
            .seismograph_tab_flag = Some(seismograph_flag);
    }

    fn seismograph_close(&self, seismograph_session: &mut SeismographSession) -> SeismographDrain {
        let seismograph_tokens = seismograph_session
            .seismograph_tabs
            .values_mut()
            .flat_map(course::seismograph_works_remove)
            .collect();
        seismograph_session.seismograph_tabs.clear();
        SeismographDrain {
            seismograph_drain_supply: Arc::clone(&seismograph_session.seismograph_supply),
            seismograph_drain_tokens: seismograph_tokens,
        }
    }

    fn seismograph_drain_run(&self, seismograph_drain: SeismographDrain) {
        if !seismograph_drain.seismograph_drain_tokens.is_empty() {
            let _ = SeismographUnit::seismograph_drain_run(
                &seismograph_drain
                    .seismograph_drain_supply
                    .seismograph_entrance,
                &seismograph_drain.seismograph_drain_tokens,
                SEISMOGRAPH_DRAIN_TIMEOUT,
            );
        }
    }
}
