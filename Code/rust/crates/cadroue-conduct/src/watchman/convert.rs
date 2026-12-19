use alloc::{string::String, vec::Vec};

use cadroue_workbench::watchman::contract::{WatchmanReply, WatchmanView};

use crate::watchman::contract::{
    WatchmanFieldSnapshot, WatchmanProfileSnapshot, WatchmanSnapshot, WatchmanViewSink,
};

pub(super) fn watchman_reply_format(watchman_reply: WatchmanReply) -> (u8, Option<String>) {
    match watchman_reply {
        WatchmanReply::WatchmanAcceptance => (1, None),
        WatchmanReply::WatchmanRejection => (2, None),
        WatchmanReply::WatchmanFailure(watchman_reason) => (3, Some(watchman_reason)),
    }
}

pub(super) unsafe fn watchman_view_send(
    watchman_view: Option<&WatchmanView>,
    conduct_context: isize,
    watchman_sink: WatchmanViewSink,
) {
    let Some(watchman_view) = watchman_view else {
        let watchman_snapshot = WatchmanSnapshot {
            watchman_presence: 0,
            watchman_fraction_presence: 0,
            watchman_persistence: 0,
            watchman_readiness: 0,
            watchman_restriction: 0,
            watchman_activation: 0,
            watchman_color_presence: 0,
            watchman_mode: 0,
            watchman_fraction: 0.0,
            watchman_color: [0.0; 3],
            watchman_profile_bytes: "".as_ptr(),
            watchman_profile_length: 0,
            watchman_fields: [].as_ptr(),
            watchman_fields_length: 0,
            watchman_profiles: [].as_ptr(),
            watchman_profiles_length: 0,
        };
        unsafe { watchman_sink(conduct_context, &watchman_snapshot) };
        return;
    };
    let watchman_fields: Vec<WatchmanFieldSnapshot> = watchman_view
        .watchman_view_fields
        .iter()
        .map(|watchman_field| WatchmanFieldSnapshot {
            watchman_name_bytes: watchman_field.watchman_field_name.as_ptr(),
            watchman_name_length: watchman_field.watchman_field_name.len(),
            watchman_value: watchman_field.watchman_field_value,
            watchman_minimum: watchman_field.watchman_field_minimum,
            watchman_maximum: watchman_field.watchman_field_maximum,
        })
        .collect();
    let watchman_profiles: Vec<WatchmanProfileSnapshot> = watchman_view
        .watchman_view_profiles
        .iter()
        .map(|watchman_profile| WatchmanProfileSnapshot {
            watchman_profile_bytes: watchman_profile.as_ptr(),
            watchman_profile_length: watchman_profile.len(),
        })
        .collect();
    let watchman_profile = watchman_view.watchman_view_profile.unwrap_or("");
    let watchman_snapshot = WatchmanSnapshot {
        watchman_presence: 1,
        watchman_fraction_presence: u8::from(watchman_view.watchman_view_fraction.is_some()),
        watchman_persistence: u8::from(watchman_view.watchman_view_persistence),
        watchman_readiness: u8::from(watchman_view.watchman_view_readiness),
        watchman_restriction: u8::from(watchman_view.watchman_view_restriction),
        watchman_activation: u8::from(watchman_view.watchman_view_activation),
        watchman_color_presence: u8::from(watchman_view.watchman_view_color.is_some()),
        watchman_mode: watchman_view.watchman_view_mode,
        watchman_fraction: watchman_view.watchman_view_fraction.unwrap_or(0.0),
        watchman_color: watchman_view.watchman_view_color.unwrap_or([0.0; 3]),
        watchman_profile_bytes: watchman_profile.as_ptr(),
        watchman_profile_length: watchman_profile.len(),
        watchman_fields: watchman_fields.as_ptr(),
        watchman_fields_length: watchman_fields.len(),
        watchman_profiles: watchman_profiles.as_ptr(),
        watchman_profiles_length: watchman_profiles.len(),
    };
    unsafe { watchman_sink(conduct_context, &watchman_snapshot) };
}
