use alloc::{string::String, vec::Vec};

use cadroue_domain::surveyor::contract::{WatchmanMetricMode, WatchmanPass};

const WATCHMAN_DIAGNOSTIC_LIMIT: usize = 16 * 1024;

pub(super) enum WatchmanReadingDraft {
    WatchmanDraftRanges(Vec<(f64, f64)>),
    WatchmanDraftTimes(Vec<f64>),
    WatchmanDraftSamples(Vec<(f64, f64)>),
}

pub(super) struct WatchmanParser {
    watchman_parser_state: WatchmanParserState,
    watchman_parser_buffer: String,
    watchman_parser_tail: Vec<u8>,
}

enum WatchmanParserState {
    WatchmanParserBlankness(Vec<(f64, f64)>),
    WatchmanParserRanges {
        watchman_ranges_items: Vec<(f64, f64)>,
        watchman_ranges_origin: &'static str,
        watchman_ranges_end: &'static str,
        watchman_ranges_moment: Option<f64>,
        watchman_ranges_duration: f64,
        watchman_ranges_cursor: f64,
    },
    WatchmanParserScene(Vec<f64>),
    WatchmanParserSamples {
        watchman_samples_items: Vec<(f64, f64)>,
        watchman_samples_key: &'static str,
        watchman_samples_moment: Option<f64>,
    },
}

impl WatchmanParser {
    pub(super) fn watchman_parser_create(
        watchman_pass: &WatchmanPass,
        watchman_duration: f64,
    ) -> Self {
        let watchman_parser_state = match watchman_pass {
            WatchmanPass::WatchmanPassBlankness { .. } => {
                WatchmanParserState::WatchmanParserBlankness(Vec::new())
            }
            WatchmanPass::WatchmanPassStillness { .. }
            | WatchmanPass::WatchmanPassSilence { .. } => {
                let (watchman_ranges_origin, watchman_ranges_end) =
                    if matches!(watchman_pass, WatchmanPass::WatchmanPassStillness { .. }) {
                        ("freeze_start: ", "freeze_end: ")
                    } else {
                        ("silence_start: ", "silence_end: ")
                    };
                WatchmanParserState::WatchmanParserRanges {
                    watchman_ranges_items: Vec::new(),
                    watchman_ranges_origin,
                    watchman_ranges_end,
                    watchman_ranges_moment: None,
                    watchman_ranges_duration: watchman_duration,
                    watchman_ranges_cursor: 0.0,
                }
            }
            WatchmanPass::WatchmanPassScene { .. } => {
                WatchmanParserState::WatchmanParserScene(Vec::new())
            }
            WatchmanPass::WatchmanPassLuminance { .. }
            | WatchmanPass::WatchmanPassVolume { .. }
            | WatchmanPass::WatchmanPassFade => {
                let watchman_samples_key = match watchman_pass {
                    WatchmanPass::WatchmanPassLuminance { .. } => "lavfi.signalstats.YAVG=",
                    WatchmanPass::WatchmanPassVolume {
                        watchman_pass_metric: WatchmanMetricMode::WatchmanMetricLufs,
                    } => "lavfi.r128.M=",
                    WatchmanPass::WatchmanPassVolume {
                        watchman_pass_metric: WatchmanMetricMode::WatchmanMetricRms,
                    } => "lavfi.astats.Overall.RMS_level=",
                    _ => "lavfi.signalstats.YHIGH=",
                };
                WatchmanParserState::WatchmanParserSamples {
                    watchman_samples_items: Vec::new(),
                    watchman_samples_key,
                    watchman_samples_moment: None,
                }
            }
        };
        WatchmanParser {
            watchman_parser_state,
            watchman_parser_buffer: String::new(),
            watchman_parser_tail: Vec::new(),
        }
    }

    pub(super) fn watchman_parser_append(&mut self, watchman_bytes: &[u8]) {
        self.watchman_tail_append(watchman_bytes);
        self.watchman_parser_buffer
            .push_str(&String::from_utf8_lossy(watchman_bytes));
        while let Some(watchman_break) = self.watchman_parser_buffer.find('\n') {
            let watchman_line = self
                .watchman_parser_buffer
                .get(..watchman_break)
                .unwrap_or_default()
                .trim_end_matches('\r');
            watchman_line_parse(&mut self.watchman_parser_state, watchman_line);
            self.watchman_parser_buffer.drain(..=watchman_break);
        }
    }

    pub(super) fn watchman_parser_finish(mut self, watchman_cursor: f64) -> WatchmanReadingDraft {
        if !self.watchman_parser_buffer.is_empty() {
            let watchman_line = self.watchman_parser_buffer.trim_end_matches('\r');
            watchman_line_parse(&mut self.watchman_parser_state, watchman_line);
            self.watchman_parser_buffer.clear();
        }
        match self.watchman_parser_state {
            WatchmanParserState::WatchmanParserBlankness(watchman_ranges) => {
                WatchmanReadingDraft::WatchmanDraftRanges(watchman_ranges)
            }
            WatchmanParserState::WatchmanParserRanges {
                mut watchman_ranges_items,
                watchman_ranges_moment,
                watchman_ranges_duration,
                watchman_ranges_cursor,
                ..
            } => {
                if let Some(watchman_origin) = watchman_ranges_moment {
                    let watchman_end_cursor =
                        if watchman_ranges_duration.is_finite() && watchman_ranges_duration > 0.0 {
                            watchman_ranges_duration
                        } else {
                            watchman_ranges_cursor.max(watchman_cursor)
                        };
                    watchman_ranges_items.push((watchman_origin, watchman_end_cursor));
                }
                WatchmanReadingDraft::WatchmanDraftRanges(watchman_ranges_items)
            }
            WatchmanParserState::WatchmanParserScene(watchman_times) => {
                WatchmanReadingDraft::WatchmanDraftTimes(watchman_times)
            }
            WatchmanParserState::WatchmanParserSamples {
                watchman_samples_items,
                ..
            } => WatchmanReadingDraft::WatchmanDraftSamples(watchman_samples_items),
        }
    }

    pub(super) fn watchman_diagnostic_read(&mut self) -> String {
        self.watchman_tail_finish();
        let mut watchman_offset = 0;
        while let Some(&watchman_byte) = self.watchman_parser_tail.get(watchman_offset) {
            if (watchman_byte & 0b1100_0000) != 0b1000_0000 {
                break;
            }
            watchman_offset += 1;
        }
        let watchman_slice = self
            .watchman_parser_tail
            .get(watchman_offset..)
            .unwrap_or_default();
        let watchman_diagnostics = String::from_utf8_lossy(watchman_slice);
        let watchman_tail_lines: Vec<&str> = watchman_diagnostics
            .lines()
            .map(str::trim)
            .filter(|watchman_line| !watchman_line.is_empty())
            .collect();
        let watchman_origin = watchman_tail_lines.len().saturating_sub(12);
        watchman_tail_lines
            .get(watchman_origin..)
            .unwrap_or_default()
            .join("\n")
    }

    fn watchman_tail_append(&mut self, watchman_bytes: &[u8]) {
        self.watchman_parser_tail.extend_from_slice(watchman_bytes);
        if self.watchman_parser_tail.len() > WATCHMAN_DIAGNOSTIC_LIMIT.saturating_mul(2) {
            self.watchman_tail_finish();
        }
    }

    fn watchman_tail_finish(&mut self) {
        if self.watchman_parser_tail.len() > WATCHMAN_DIAGNOSTIC_LIMIT {
            let watchman_excess = self.watchman_parser_tail.len() - WATCHMAN_DIAGNOSTIC_LIMIT;
            self.watchman_parser_tail.drain(..watchman_excess);
        }
    }
}

fn watchman_line_parse(watchman_state: &mut WatchmanParserState, watchman_line: &str) {
    match watchman_state {
        WatchmanParserState::WatchmanParserBlankness(watchman_ranges) => {
            if let (Some(watchman_origin), Some(watchman_end)) = (
                watchman_field_read(watchman_line, "black_start:"),
                watchman_field_read(watchman_line, "black_end:"),
            ) {
                watchman_ranges.push((watchman_origin, watchman_end));
            }
        }
        WatchmanParserState::WatchmanParserRanges {
            watchman_ranges_items,
            watchman_ranges_origin,
            watchman_ranges_end,
            watchman_ranges_moment,
            watchman_ranges_cursor,
            ..
        } => {
            if let Some(watchman_origin) =
                watchman_field_read(watchman_line, watchman_ranges_origin)
            {
                *watchman_ranges_cursor = watchman_ranges_cursor.max(watchman_origin);
                *watchman_ranges_moment = Some(watchman_origin);
                return;
            }
            if let Some(watchman_end) = watchman_field_read(watchman_line, watchman_ranges_end) {
                *watchman_ranges_cursor = watchman_ranges_cursor.max(watchman_end);
                if let Some(watchman_origin) = watchman_ranges_moment.take() {
                    watchman_ranges_items.push((watchman_origin, watchman_end));
                }
            }
        }
        WatchmanParserState::WatchmanParserScene(watchman_times) => {
            if let Some(watchman_moment) = watchman_field_read(watchman_line, "lavfi.scd.time=") {
                watchman_times.push(watchman_moment);
            }
        }
        WatchmanParserState::WatchmanParserSamples {
            watchman_samples_items,
            watchman_samples_key,
            watchman_samples_moment,
        } => {
            if let Some(watchman_origin) = watchman_field_read(watchman_line, "pts_time:") {
                *watchman_samples_moment = Some(watchman_origin);
                return;
            }
            if let Some(watchman_value) = watchman_sample_read(watchman_line, watchman_samples_key)
                && let Some(watchman_moment) = watchman_samples_moment.take()
            {
                watchman_samples_items.push((watchman_moment, watchman_value));
            }
        }
    }
}

fn watchman_number_parse(watchman_line: &str, watchman_key: &str) -> Option<f64> {
    let (_, watchman_rest) = watchman_line.split_once(watchman_key)?;
    watchman_rest.split_whitespace().next()?.parse::<f64>().ok()
}

fn watchman_field_read(watchman_line: &str, watchman_key: &str) -> Option<f64> {
    watchman_number_parse(watchman_line, watchman_key)
        .filter(|watchman_value| watchman_value.is_finite())
}

fn watchman_sample_read(watchman_line: &str, watchman_key: &str) -> Option<f64> {
    watchman_number_parse(watchman_line, watchman_key).filter(|watchman_value| {
        watchman_value.is_finite()
            || (watchman_value.is_infinite() && watchman_value.is_sign_negative())
    })
}
