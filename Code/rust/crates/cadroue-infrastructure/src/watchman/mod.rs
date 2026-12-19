mod command;
pub mod contract;
mod parse;

use alloc::{string::String, sync::Arc, vec::Vec};

use cadroue_domain::notary::contract::NOTARY_MICROSECOND_SCALE;
use cadroue_domain::surveyor::SurveyorEntrance;
use cadroue_domain::surveyor::contract::{
    SurveyorContract as _, SurveyorRange, SurveyorSample, WatchmanPass, WatchmanReading,
    WatchmanRefusal, WatchmanScanOrder, WatchmanScanPort,
};

use crate::courier::contract::{
    COURIER_PIPE_MILLISECONDS, COURIER_SLICE_MILLISECONDS, COURIER_WAIT_MILLISECONDS,
    CourierStreamEnd, CourierStreamOrder, CourierStreamPort, CourierStreamSink,
};
use crate::watchman::contract::WatchmanContract;
use crate::wicket::WicketEntrance;
use crate::wicket::contract::{WicketContract as _, WicketPort};

pub struct WatchmanEntrance {
    watchman_entrance_runner: Arc<dyn CourierStreamPort>,
    watchman_entrance_gate: Arc<dyn WicketPort>,
}

impl WatchmanContract for WatchmanEntrance {
    fn watchman_entrance_create(
        watchman_runner: Arc<dyn CourierStreamPort>,
        watchman_gate: Arc<dyn WicketPort>,
    ) -> Self {
        WatchmanEntrance {
            watchman_entrance_runner: watchman_runner,
            watchman_entrance_gate: watchman_gate,
        }
    }
}

impl WatchmanScanPort for WatchmanEntrance {
    fn watchman_pass_scan(
        &self,
        watchman_order: &WatchmanScanOrder,
        watchman_pass: &WatchmanPass,
        watchman_cancellation: &(dyn Fn() -> bool + Send + Sync),
        watchman_fraction: &dyn Fn(f64),
    ) -> Result<WatchmanReading, WatchmanRefusal> {
        WicketEntrance.wicket_work_apply(
            self.watchman_entrance_gate.as_ref(),
            watchman_cancellation,
            || WatchmanRefusal::WatchmanRefusalCancellation,
            || {
                if watchman_order.watchman_order_path.trim().is_empty() {
                    return Err(WatchmanRefusal::WatchmanRefusalFailure(String::from(
                        "Detection source is missing or unreadable.",
                    )));
                }
                self.watchman_stage_run(
                    watchman_order,
                    watchman_pass,
                    watchman_cancellation,
                    watchman_fraction,
                )
            },
        )
    }
}

impl WatchmanEntrance {
    fn watchman_stage_run(
        &self,
        watchman_order: &WatchmanScanOrder,
        watchman_pass: &WatchmanPass,
        watchman_cancellation: &(dyn Fn() -> bool + Send + Sync),
        watchman_fraction: &dyn Fn(f64),
    ) -> Result<WatchmanReading, WatchmanRefusal> {
        let watchman_stage_order = CourierStreamOrder {
            courier_stream_executable: watchman_order.watchman_order_encoder.clone(),
            courier_stream_arguments: command::watchman_arguments_build(
                watchman_pass,
                &watchman_order.watchman_order_path,
            ),
            courier_stream_level: String::new(),
            courier_stream_slice: COURIER_SLICE_MILLISECONDS,
            courier_stream_timeout: COURIER_WAIT_MILLISECONDS,
            courier_stream_drain: COURIER_PIPE_MILLISECONDS,
        };
        let watchman_duration = watchman_order.watchman_order_duration;
        let mut watchman_parser =
            parse::WatchmanParser::watchman_parser_create(watchman_pass, watchman_duration);
        let mut watchman_buffer_line = String::new();
        let mut watchman_cursor = 0.0_f64;
        watchman_fraction(0.0);

        let mut watchman_output_append = |watchman_bytes: &[u8]| {
            watchman_buffer_line.push_str(&String::from_utf8_lossy(watchman_bytes));
            while let Some(watchman_break) = watchman_buffer_line.find('\n') {
                let watchman_entry = watchman_buffer_line
                    .get(..watchman_break)
                    .unwrap_or_default()
                    .trim();
                let watchman_microseconds = watchman_entry
                    .strip_prefix("out_time_us=")
                    .or_else(|| watchman_entry.strip_prefix("out_time_ms="))
                    .and_then(|watchman_value| watchman_value.trim().parse::<f64>().ok());
                if let Some(watchman_microseconds) = watchman_microseconds {
                    let watchman_seconds = watchman_microseconds * NOTARY_MICROSECOND_SCALE.recip();
                    if watchman_seconds.is_finite() {
                        if watchman_seconds > 0.0 {
                            watchman_cursor = watchman_cursor.max(watchman_seconds);
                        }
                        if watchman_duration > 0.0 && watchman_duration.is_finite() {
                            watchman_fraction(
                                (watchman_seconds * watchman_duration.recip()).clamp(0.0, 1.0),
                            );
                        }
                    }
                }
                watchman_buffer_line.drain(..=watchman_break);
            }
        };
        let mut watchman_diagnostic_append =
            |watchman_bytes: &[u8]| watchman_parser.watchman_parser_append(watchman_bytes);
        let mut watchman_sink = CourierStreamSink {
            courier_stream_output: &mut watchman_output_append,
            courier_stream_diagnostic: &mut watchman_diagnostic_append,
        };
        let watchman_outcome = self.watchman_entrance_runner.courier_stream_run(
            &watchman_stage_order,
            &mut watchman_sink,
            watchman_cancellation,
        );

        match watchman_outcome.courier_stream_end {
            CourierStreamEnd::CourierStreamStoppage => {
                Err(WatchmanRefusal::WatchmanRefusalCancellation)
            }
            CourierStreamEnd::CourierStreamRefusal(watchman_detail)
            | CourierStreamEnd::CourierStreamUncertainty(watchman_detail) => {
                Err(WatchmanRefusal::WatchmanRefusalFailure(watchman_detail))
            }
            CourierStreamEnd::CourierStreamExit(0) => {
                if let Some(watchman_detail) = watchman_outcome
                    .courier_stream_output
                    .or(watchman_outcome.courier_stream_diagnostic)
                    .or(watchman_outcome.courier_stream_cleanup)
                {
                    return Err(WatchmanRefusal::WatchmanRefusalFailure(watchman_detail));
                }
                watchman_fraction(1.0);
                Ok(watchman_reading_resolve(
                    watchman_parser.watchman_parser_finish(watchman_cursor),
                ))
            }
            CourierStreamEnd::CourierStreamExit(watchman_exit_code) => {
                Err(WatchmanRefusal::WatchmanRefusalExit {
                    watchman_exit_code,
                    watchman_exit_detail: watchman_parser.watchman_diagnostic_read(),
                })
            }
        }
    }
}

fn watchman_reading_resolve(watchman_draft: parse::WatchmanReadingDraft) -> WatchmanReading {
    match watchman_draft {
        parse::WatchmanReadingDraft::WatchmanDraftRanges(watchman_ranges) => {
            let watchman_items: Vec<SurveyorRange> = watchman_ranges
                .into_iter()
                .filter_map(|(watchman_origin, watchman_end)| {
                    let watchman_origin_span =
                        SurveyorEntrance::surveyor_span_resolve(watchman_origin);
                    let watchman_end_span = SurveyorEntrance::surveyor_span_resolve(watchman_end);
                    (watchman_end_span > watchman_origin_span).then_some(SurveyorRange {
                        surveyor_range_origin: watchman_origin_span,
                        surveyor_range_end: watchman_end_span,
                    })
                })
                .collect();
            WatchmanReading::WatchmanReadingRanges(watchman_items)
        }
        parse::WatchmanReadingDraft::WatchmanDraftTimes(watchman_times) => {
            WatchmanReading::WatchmanReadingTimes(
                watchman_times
                    .into_iter()
                    .map(SurveyorEntrance::surveyor_span_resolve)
                    .collect(),
            )
        }
        parse::WatchmanReadingDraft::WatchmanDraftSamples(watchman_samples) => {
            let mut watchman_items: Vec<SurveyorSample> = watchman_samples
                .into_iter()
                .map(|(watchman_moment, watchman_value)| SurveyorSample {
                    surveyor_sample_time: SurveyorEntrance::surveyor_span_resolve(watchman_moment),
                    surveyor_sample_value: watchman_value,
                })
                .collect();
            watchman_items.sort_by_key(|watchman_sample| watchman_sample.surveyor_sample_time);
            WatchmanReading::WatchmanReadingSamples(watchman_items)
        }
    }
}
