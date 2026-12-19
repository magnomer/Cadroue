use alloc::string::String;

use cadroue_workbench::preference::contract::{
    PreferenceApplyResult, PreferenceCleanupRefusal, PreferenceCommitReading,
    PreferenceReadingNotice, PreferenceRefusal, PreferenceSnapshot, PremisesCause, PremisesVerb,
};

use crate::troupe::contract::{
    TroupeCommitItem, TroupeCommitSink, TroupeSnapshotInput, TroupeSnapshotItem,
    TroupeSnapshotSink, TroupeWideItem,
};

unsafe fn troupe_wide_read(troupe_item: TroupeWideItem) -> String {
    unsafe { super::troupe_wide_read(troupe_item.troupe_unit, troupe_item.troupe_length) }
}

pub(super) unsafe fn troupe_snapshot_parse(
    troupe_input: &TroupeSnapshotInput,
) -> PreferenceSnapshot {
    PreferenceSnapshot {
        preference_confirmation: troupe_input.troupe_confirmation != 0,
        preference_relay_emptying: troupe_input.troupe_relay_emptying != 0,
        preference_verbosity: troupe_input.troupe_verbosity != 0,
        preference_workspace_storage: troupe_input.troupe_storage_mode != 0,
        preference_overlap_allowance: troupe_input.troupe_overlap_allowance != 0,
        preference_failure_suspension: troupe_input.troupe_failure_suspension != 0,
        preference_format_level: unsafe { troupe_wide_read(troupe_input.troupe_format_level) },
        preference_frame_level: unsafe { troupe_wide_read(troupe_input.troupe_frame_level) },
        preference_wave_level: unsafe { troupe_wide_read(troupe_input.troupe_wave_level) },
        preference_auto_activity: troupe_input.troupe_auto_activity != 0,
        preference_cleanup_activity: troupe_input.troupe_cleanup_activity != 0,
        preference_cleanup_days: troupe_input.troupe_cleanup_days,
        preference_media_folder: unsafe { troupe_wide_read(troupe_input.troupe_media_folder) },
        preference_list_sharing: troupe_input.troupe_list_sharing != 0,
        preference_workspace_folder: unsafe {
            troupe_wide_read(troupe_input.troupe_location_folder)
        },
        preference_layout_mode: unsafe { troupe_wide_read(troupe_input.troupe_layout_mode) },
        preference_wheel_mode: unsafe { troupe_wide_read(troupe_input.troupe_wheel_mode) },
        preference_drag_mode: troupe_input.troupe_drag_mode != 0,
        preference_developer_mode: troupe_input.troupe_developer_mode != 0,
        preference_language: unsafe { troupe_wide_read(troupe_input.troupe_language) },
        preference_startup_mode: unsafe { troupe_wide_read(troupe_input.troupe_startup_mode) },
        preference_startup_tabs: unsafe { troupe_wide_read(troupe_input.troupe_startup_tabs) },
        preference_media_status: troupe_input.troupe_media_status != 0,
        preference_autoplay: troupe_input.troupe_autoplay != 0,
        preference_volume_mode: unsafe { troupe_wide_read(troupe_input.troupe_volume_mode) },
        preference_volume_default: troupe_input.troupe_volume_default,
        preference_preview_engine: unsafe { troupe_wide_read(troupe_input.troupe_preview_engine) },
        preference_timeline_order: unsafe { troupe_wide_read(troupe_input.troupe_timeline_order) },
        preference_frame_pixels: troupe_input.troupe_frame_pixels,
        preference_frame_delay: troupe_input.troupe_frame_delay,
        preference_wave_default: troupe_input.troupe_wave_default != 0,
        preference_section_palette: unsafe {
            troupe_wide_read(troupe_input.troupe_section_palette)
        },
        preference_retry_status: troupe_input.troupe_retry_status != 0,
        preference_retry_maximum: troupe_input.troupe_retry_maximum,
    }
}

pub(super) unsafe fn troupe_snapshot_send(
    troupe_snapshot: &PreferenceSnapshot,
    troupe_context: isize,
    troupe_sink: TroupeSnapshotSink,
) {
    let troupe_item = TroupeSnapshotItem {
        troupe_confirmation: u8::from(troupe_snapshot.preference_confirmation),
        troupe_relay_emptying: u8::from(troupe_snapshot.preference_relay_emptying),
        troupe_verbosity: u8::from(troupe_snapshot.preference_verbosity),
        troupe_storage_mode: u8::from(troupe_snapshot.preference_workspace_storage),
        troupe_overlap_allowance: u8::from(troupe_snapshot.preference_overlap_allowance),
        troupe_failure_suspension: u8::from(troupe_snapshot.preference_failure_suspension),
        troupe_format_level: super::troupe_string_build(&troupe_snapshot.preference_format_level),
        troupe_frame_level: super::troupe_string_build(&troupe_snapshot.preference_frame_level),
        troupe_wave_level: super::troupe_string_build(&troupe_snapshot.preference_wave_level),
        troupe_auto_activity: u8::from(troupe_snapshot.preference_auto_activity),
        troupe_cleanup_activity: u8::from(troupe_snapshot.preference_cleanup_activity),
        troupe_cleanup_days: troupe_snapshot.preference_cleanup_days,
        troupe_media_folder: super::troupe_string_build(&troupe_snapshot.preference_media_folder),
        troupe_list_sharing: u8::from(troupe_snapshot.preference_list_sharing),
        troupe_location_folder: super::troupe_string_build(
            &troupe_snapshot.preference_workspace_folder,
        ),
        troupe_layout_mode: super::troupe_string_build(&troupe_snapshot.preference_layout_mode),
        troupe_wheel_mode: super::troupe_string_build(&troupe_snapshot.preference_wheel_mode),
        troupe_drag_mode: u8::from(troupe_snapshot.preference_drag_mode),
        troupe_developer_mode: u8::from(troupe_snapshot.preference_developer_mode),
        troupe_language: super::troupe_string_build(&troupe_snapshot.preference_language),
        troupe_startup_mode: super::troupe_string_build(&troupe_snapshot.preference_startup_mode),
        troupe_startup_tabs: super::troupe_string_build(&troupe_snapshot.preference_startup_tabs),
        troupe_media_status: u8::from(troupe_snapshot.preference_media_status),
        troupe_autoplay: u8::from(troupe_snapshot.preference_autoplay),
        troupe_volume_mode: super::troupe_string_build(&troupe_snapshot.preference_volume_mode),
        troupe_volume_default: troupe_snapshot.preference_volume_default,
        troupe_preview_engine: super::troupe_string_build(
            &troupe_snapshot.preference_preview_engine,
        ),
        troupe_timeline_order: super::troupe_string_build(
            &troupe_snapshot.preference_timeline_order,
        ),
        troupe_frame_pixels: troupe_snapshot.preference_frame_pixels,
        troupe_frame_delay: troupe_snapshot.preference_frame_delay,
        troupe_wave_default: u8::from(troupe_snapshot.preference_wave_default),
        troupe_section_palette: super::troupe_string_build(
            &troupe_snapshot.preference_section_palette,
        ),
        troupe_retry_status: u8::from(troupe_snapshot.preference_retry_status),
        troupe_retry_maximum: troupe_snapshot.preference_retry_maximum,
    };
    unsafe { troupe_sink(troupe_context, &troupe_item) };
}

pub(super) unsafe fn troupe_commit_send(
    troupe_reading: PreferenceCommitReading,
    troupe_context: isize,
    troupe_sink: TroupeCommitSink,
) {
    let (troupe_apply_kind, troupe_apply_detail) =
        troupe_apply_format(troupe_reading.preference_commit_result);
    let troupe_detail = troupe_apply_detail.unwrap_or_default();
    let troupe_item = TroupeCommitItem {
        troupe_apply_kind,
        troupe_apply_detail: super::troupe_string_build(&troupe_detail),
    };
    unsafe { troupe_sink(troupe_context, &troupe_item) };
}

pub(super) fn troupe_cleanup_format(
    troupe_refusal: PreferenceCleanupRefusal,
) -> (u8, Option<String>) {
    match troupe_refusal {
        PreferenceCleanupRefusal::PreferenceActiveWork => (19, None),
        PreferenceCleanupRefusal::PreferenceOperationRefusal(troupe_cause) => {
            (15, Some(troupe_cause_format(troupe_cause)))
        }
        PreferenceCleanupRefusal::PreferenceCleanupSetting(troupe_setting) => {
            troupe_refusal_format(troupe_setting)
        }
    }
}

pub(super) fn troupe_notice_write(troupe_notice: &PreferenceReadingNotice) -> (u8, &str) {
    match troupe_notice {
        PreferenceReadingNotice::PreferenceAdjustmentNotice(troupe_detail) => (1, troupe_detail),
    }
}

pub(super) const fn troupe_verb_parse(troupe_verb: u8) -> Option<PremisesVerb> {
    match troupe_verb {
        0 => Some(PremisesVerb::PremisesVerbClearance),
        1 => Some(PremisesVerb::PremisesVerbRestoration),
        2 => Some(PremisesVerb::PremisesVerbDeletion),
        _ => None,
    }
}

pub(super) const fn troupe_verb_write(troupe_verb: PremisesVerb) -> u8 {
    match troupe_verb {
        PremisesVerb::PremisesVerbClearance => 0,
        PremisesVerb::PremisesVerbRestoration => 1,
        PremisesVerb::PremisesVerbDeletion => 2,
    }
}

fn troupe_cause_format(troupe_cause: PremisesCause) -> String {
    match troupe_cause {
        PremisesCause::PremisesCauseOccupancy(troupe_detail)
        | PremisesCause::PremisesCauseUnavailability(troupe_detail)
        | PremisesCause::PremisesCauseInvalidity(troupe_detail)
        | PremisesCause::PremisesCauseFailure(troupe_detail) => troupe_detail,
    }
}

pub(super) fn troupe_refusal_format(troupe_refusal: PreferenceRefusal) -> (u8, Option<String>) {
    match troupe_refusal {
        PreferenceRefusal::PreferenceRefusalAbsence => (4, None),
        PreferenceRefusal::PreferenceRefusalIntegrity => (5, None),
        PreferenceRefusal::PreferenceRefusalActivation => (6, None),
        PreferenceRefusal::PreferenceRefusalValue => (7, None),
        PreferenceRefusal::PreferenceRefusalConflict => (8, None),
        PreferenceRefusal::PreferenceRefusalFailure(troupe_detail) => (13, Some(troupe_detail)),
        PreferenceRefusal::PreferenceRefusalWork(troupe_detail) => (14, Some(troupe_detail)),
        PreferenceRefusal::PreferenceRefusalOperation(troupe_cause) => {
            (15, Some(troupe_cause_format(troupe_cause)))
        }
        PreferenceRefusal::PreferenceRefusalStandstill => (16, None),
        PreferenceRefusal::PreferenceRefusalRepetition => (18, None),
    }
}

fn troupe_apply_format(troupe_result: Option<PreferenceApplyResult>) -> (u8, Option<String>) {
    match troupe_result {
        None => (0, None),
        Some(PreferenceApplyResult::PreferenceApplyCompletion) => (1, None),
        Some(PreferenceApplyResult::PreferenceApplyOccupancy(troupe_detail)) => {
            (3, Some(troupe_detail))
        }
        Some(PreferenceApplyResult::PreferenceApplyConflict) => (4, None),
    }
}
