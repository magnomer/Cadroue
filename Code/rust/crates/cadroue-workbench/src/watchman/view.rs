use alloc::{string::String, vec::Vec};

use cadroue_application::watchman::contract::WatchmanRefusal;

use super::contract::{
    WatchmanExit, WatchmanField, WatchmanNotice, WatchmanReply, WatchmanReport, WatchmanSetting,
    WatchmanView,
};
use super::session::{self, WatchmanState, WatchmanTab};
use super::setting;

pub(super) fn watchman_view_read(
    watchman_state: &WatchmanState,
    watchman_tab: [u8; 16],
    watchman_kind: Option<i32>,
) -> WatchmanView {
    let watchman_default_tab;
    let watchman_default_setting;
    let (watchman_entry, watchman_setting) = match watchman_state.watchman_tabs.get(&watchman_tab) {
        Some(watchman_entry) => (
            watchman_entry,
            session::watchman_setting_read(watchman_entry, watchman_kind),
        ),
        None => {
            watchman_default_tab = WatchmanTab::default();
            watchman_default_setting = watchman_kind.and_then(setting::watchman_setting_create);
            (&watchman_default_tab, watchman_default_setting.as_ref())
        }
    };
    let watchman_slots = match watchman_setting {
        Some(watchman_setting) => (
            setting::watchman_slots_read(watchman_setting),
            setting::watchman_tokens_read(watchman_setting),
            setting::watchman_profile_read(watchman_setting),
        ),
        None => (Vec::new(), &[] as &[&str], None),
    };
    watchman_view_build(watchman_entry, watchman_setting, watchman_slots)
}

fn watchman_view_build(
    watchman_entry: &WatchmanTab,
    watchman_setting: Option<&WatchmanSetting>,
    (watchman_fields, watchman_profiles, watchman_profile): (
        Vec<WatchmanField>,
        &'static [&'static str],
        Option<&'static str>,
    ),
) -> WatchmanView {
    WatchmanView {
        watchman_view_fraction: watchman_entry
            .watchman_activity
            .as_ref()
            .map(|watchman_activity| watchman_activity.watchman_fraction),
        watchman_view_restriction: watchman_entry.watchman_restriction,
        watchman_view_persistence: watchman_entry.watchman_persistence,
        watchman_view_readiness: !watchman_entry.watchman_restriction
            && watchman_entry.watchman_source.is_some()
            && watchman_entry
                .watchman_settings
                .iter()
                .any(|watchman_setting| watchman_setting.watchman_setting_activation),
        watchman_view_activation: watchman_setting
            .is_some_and(|watchman_setting| watchman_setting.watchman_setting_activation),
        watchman_view_fields: watchman_fields,
        watchman_view_mode: watchman_setting
            .map_or(0, |watchman_setting| watchman_setting.watchman_setting_mode),
        watchman_view_profiles: watchman_profiles,
        watchman_view_profile: watchman_profile,
        watchman_view_color: watchman_setting
            .filter(|watchman_setting| {
                watchman_setting.watchman_setting_kind == 0
                    && watchman_setting.watchman_setting_mode == 1
            })
            .map(|watchman_setting| {
                [
                    watchman_setting.watchman_setting_hue,
                    watchman_setting.watchman_setting_saturation,
                    watchman_setting.watchman_setting_brightness,
                ]
            }),
    }
}

pub(super) fn watchman_failure_build(
    watchman_opening: u64,
    watchman_receipt: Option<WatchmanReply>,
    watchman_reply: WatchmanReply,
) -> Option<WatchmanReport> {
    let mut watchman_list = Vec::new();
    if let Some(WatchmanReply::WatchmanFailure(watchman_detail)) = watchman_receipt {
        watchman_list.push(watchman_detail);
    }
    match watchman_reply {
        WatchmanReply::WatchmanFailure(watchman_reason) => watchman_list.push(watchman_reason),
        WatchmanReply::WatchmanRejection => watchman_list.push(String::from(
            "Detection could not start. Enable a detector and try again.",
        )),
        WatchmanReply::WatchmanAcceptance => {}
    }
    (!watchman_list.is_empty())
        .then(|| WatchmanReport::WatchmanStartFailure(watchman_opening, watchman_list.join("\n")))
}

fn watchman_activity_update(
    watchman_state: &mut WatchmanState,
    watchman_tab: [u8; 16],
    watchman_serial: u64,
    watchman_notice_path: &str,
    watchman_fraction: Option<f64>,
) -> Option<u64> {
    let watchman_entry = watchman_state.watchman_tabs.get_mut(&watchman_tab)?;
    let watchman_source = watchman_entry.watchman_source.as_ref()?;
    let watchman_opening = watchman_source.watchman_source_opening;
    let watchman_activity = watchman_entry.watchman_activity.as_mut()?;
    if watchman_activity.watchman_serial != watchman_serial
        || watchman_notice_path != watchman_source.watchman_source_path
    {
        return None;
    }
    if let Some(watchman_value) = watchman_fraction {
        watchman_activity.watchman_fraction = watchman_value;
    } else {
        watchman_entry.watchman_activity = None;
    }
    Some(watchman_opening)
}

pub(super) fn watchman_notice_apply(
    watchman_state: &mut WatchmanState,
    watchman_tab: [u8; 16],
    watchman_serial: u64,
    watchman_report: WatchmanReport,
) -> Option<WatchmanNotice> {
    match watchman_report {
        WatchmanReport::WatchmanFractionNotice {
            watchman_notice_path,
            watchman_notice_fraction,
        } => {
            let watchman_opening = watchman_activity_update(
                watchman_state,
                watchman_tab,
                watchman_serial,
                &watchman_notice_path,
                Some(watchman_notice_fraction),
            )?;
            Some(WatchmanNotice::WatchmanFractionNotice(watchman_opening))
        }
        WatchmanReport::WatchmanCompletionNotice {
            watchman_notice_path,
            watchman_notice_reply,
        } => {
            let watchman_opening = watchman_activity_update(
                watchman_state,
                watchman_tab,
                watchman_serial,
                &watchman_notice_path,
                None,
            )?;
            Some(match watchman_notice_reply {
                Ok(watchman_pieces) => {
                    WatchmanNotice::WatchmanNoticeCompletion(watchman_opening, watchman_pieces)
                }
                Err(WatchmanRefusal::WatchmanRefusalCancellation) => {
                    WatchmanNotice::WatchmanNoticeCancellation(watchman_opening)
                }
                Err(WatchmanRefusal::WatchmanRefusalFailure(watchman_reason)) => {
                    WatchmanNotice::WatchmanNoticeFailure(watchman_opening, None, watchman_reason)
                }
                Err(WatchmanRefusal::WatchmanRefusalExit(watchman_exit, watchman_detail)) => {
                    WatchmanNotice::WatchmanNoticeFailure(
                        watchman_opening,
                        Some(WatchmanExit {
                            watchman_exit_code: watchman_exit.watchman_exit_code,
                            watchman_exit_key: watchman_exit.watchman_exit_key,
                            watchman_exit_symbol: watchman_exit.watchman_exit_symbol,
                            watchman_exit_visibility: watchman_exit.watchman_exit_visibility,
                        }),
                        watchman_detail,
                    )
                }
                Err(WatchmanRefusal::WatchmanRefusalCeiling) => {
                    WatchmanNotice::WatchmanNoticeCeiling(watchman_opening)
                }
            })
        }
        WatchmanReport::WatchmanStartFailure(watchman_opening, watchman_detail) => Some(
            WatchmanNotice::WatchmanNoticeFailure(watchman_opening, None, watchman_detail),
        ),
    }
}
