use cadroue_domain::preference::contract::{
    PreferenceActivationReading, PreferenceCleanupRefusal, PreferenceReadingNotice,
    PreferenceRefusal, PreferenceSnapshot, PreferenceStartupReading, PreferenceVersion,
    PreferenceWorkspaceReading, PreferenceWorkspaceSummary, PremisesCause, PremisesFailure,
    PremisesOutcome, PremisesVerb,
};

use crate::preference::contract::{
    PreferenceCleanRefusal, PreferenceData, PreferenceFileRefusal, PreferenceFolderObservation,
    PreferenceMoveReading, PreferenceReadNotice, PreferenceStartReading, PreferenceState,
    PremisesAction, PremisesIssue, PremisesRefusal, PremisesSummary,
};

pub(super) fn preference_data_convert(preference_snapshot: &PreferenceSnapshot) -> PreferenceData {
    PreferenceData {
        preference_confirmation: preference_snapshot.preference_confirmation,
        preference_relay_emptying: preference_snapshot.preference_relay_emptying,
        preference_verbosity: preference_snapshot.preference_verbosity,
        preference_workspace_storage: preference_snapshot.preference_workspace_storage,
        preference_overlap_allowance: preference_snapshot.preference_overlap_allowance,
        preference_failure_suspension: preference_snapshot.preference_failure_suspension,
        preference_format_level: preference_snapshot.preference_format_level.clone(),
        preference_frame_level: preference_snapshot.preference_frame_level.clone(),
        preference_wave_level: preference_snapshot.preference_wave_level.clone(),
        preference_auto_activity: preference_snapshot.preference_auto_activity,
        preference_cleanup_activity: preference_snapshot.preference_cleanup_activity,
        preference_cleanup_days: preference_snapshot.preference_cleanup_days,
        preference_media_folder: preference_snapshot.preference_media_folder.clone(),
        preference_list_sharing: preference_snapshot.preference_list_sharing,
        preference_workspace_folder: preference_snapshot.preference_workspace_folder.clone(),
        preference_layout_mode: preference_snapshot.preference_layout_mode.clone(),
        preference_wheel_mode: preference_snapshot.preference_wheel_mode.clone(),
        preference_drag_mode: preference_snapshot.preference_drag_mode,
        preference_developer_mode: preference_snapshot.preference_developer_mode,
        preference_language: preference_snapshot.preference_language.clone(),
        preference_startup_mode: preference_snapshot.preference_startup_mode.clone(),
        preference_startup_tabs: preference_snapshot.preference_startup_tabs.clone(),
        preference_media_status: preference_snapshot.preference_media_status,
        preference_autoplay: preference_snapshot.preference_autoplay,
        preference_volume_mode: preference_snapshot.preference_volume_mode.clone(),
        preference_volume_default: preference_snapshot.preference_volume_default,
        preference_preview_engine: preference_snapshot.preference_preview_engine.clone(),
        preference_timeline_order: preference_snapshot.preference_timeline_order.clone(),
        preference_frame_pixels: preference_snapshot.preference_frame_pixels,
        preference_frame_delay: preference_snapshot.preference_frame_delay,
        preference_wave_default: preference_snapshot.preference_wave_default,
        preference_section_palette: preference_snapshot.preference_section_palette.clone(),
        preference_retry_status: preference_snapshot.preference_retry_status,
        preference_retry_maximum: preference_snapshot.preference_retry_maximum,
    }
}

pub(super) fn preference_state_convert(preference_state: PreferenceState) -> PreferenceVersion {
    let preference_data = preference_state.preference_data;
    PreferenceVersion {
        preference_revision: preference_state.preference_revision,
        preference_snapshot: PreferenceSnapshot {
            preference_confirmation: preference_data.preference_confirmation,
            preference_relay_emptying: preference_data.preference_relay_emptying,
            preference_verbosity: preference_data.preference_verbosity,
            preference_workspace_storage: preference_data.preference_workspace_storage,
            preference_overlap_allowance: preference_data.preference_overlap_allowance,
            preference_failure_suspension: preference_data.preference_failure_suspension,
            preference_format_level: preference_data.preference_format_level,
            preference_frame_level: preference_data.preference_frame_level,
            preference_wave_level: preference_data.preference_wave_level,
            preference_auto_activity: preference_data.preference_auto_activity,
            preference_cleanup_activity: preference_data.preference_cleanup_activity,
            preference_cleanup_days: preference_data.preference_cleanup_days,
            preference_media_folder: preference_data.preference_media_folder,
            preference_list_sharing: preference_data.preference_list_sharing,
            preference_workspace_folder: preference_data.preference_workspace_folder,
            preference_layout_mode: preference_data.preference_layout_mode,
            preference_wheel_mode: preference_data.preference_wheel_mode,
            preference_drag_mode: preference_data.preference_drag_mode,
            preference_developer_mode: preference_data.preference_developer_mode,
            preference_language: preference_data.preference_language,
            preference_startup_mode: preference_data.preference_startup_mode,
            preference_startup_tabs: preference_data.preference_startup_tabs,
            preference_media_status: preference_data.preference_media_status,
            preference_autoplay: preference_data.preference_autoplay,
            preference_volume_mode: preference_data.preference_volume_mode,
            preference_volume_default: preference_data.preference_volume_default,
            preference_preview_engine: preference_data.preference_preview_engine,
            preference_timeline_order: preference_data.preference_timeline_order,
            preference_frame_pixels: preference_data.preference_frame_pixels,
            preference_frame_delay: preference_data.preference_frame_delay,
            preference_wave_default: preference_data.preference_wave_default,
            preference_section_palette: preference_data.preference_section_palette,
            preference_retry_status: preference_data.preference_retry_status,
            preference_retry_maximum: preference_data.preference_retry_maximum,
        },
    }
}

pub(super) fn preference_activation_convert(
    preference_reading: PreferenceMoveReading,
) -> PreferenceActivationReading {
    match preference_reading {
        PreferenceMoveReading::PreferenceMoveAcceptance(preference_state) => {
            PreferenceActivationReading::PreferenceActivationAcceptance(preference_state_convert(
                preference_state,
            ))
        }
        PreferenceMoveReading::PreferenceMoveOccupancy(preference_detail) => {
            PreferenceActivationReading::PreferenceActivationOccupancy(preference_detail)
        }
        PreferenceMoveReading::PreferenceMoveConflict => {
            PreferenceActivationReading::PreferenceActivationConflict
        }
    }
}

pub(super) fn preference_notice_convert(
    preference_notice: PreferenceReadNotice,
) -> PreferenceReadingNotice {
    match preference_notice {
        PreferenceReadNotice::PreferenceNoticeAdjustment(preference_detail) => {
            PreferenceReadingNotice::PreferenceAdjustmentNotice(preference_detail)
        }
    }
}

pub(super) fn premises_action_convert(premises_verb: PremisesVerb) -> PremisesAction {
    match premises_verb {
        PremisesVerb::PremisesVerbClearance => PremisesAction::PremisesActionClearance,
        PremisesVerb::PremisesVerbRestoration => PremisesAction::PremisesActionRestoration,
        PremisesVerb::PremisesVerbDeletion => PremisesAction::PremisesActionDeletion,
    }
}

fn premises_verb_convert(premises_action: PremisesAction) -> PremisesVerb {
    match premises_action {
        PremisesAction::PremisesActionClearance => PremisesVerb::PremisesVerbClearance,
        PremisesAction::PremisesActionRestoration => PremisesVerb::PremisesVerbRestoration,
        PremisesAction::PremisesActionDeletion => PremisesVerb::PremisesVerbDeletion,
    }
}

fn premises_failure_convert(premises_issue: PremisesIssue) -> PremisesFailure {
    PremisesFailure {
        premises_failure_entry: premises_issue.premises_issue_entry,
        premises_failure_reason: premises_issue.premises_issue_reason,
    }
}

pub(super) fn premises_summary_convert(premises_summary: PremisesSummary) -> PremisesOutcome {
    PremisesOutcome {
        premises_result_verb: premises_verb_convert(premises_summary.premises_summary_action),
        premises_removed_count: premises_summary.premises_removed_count,
        premises_kept_count: premises_summary.premises_kept_count,
        premises_empty_status: premises_summary.premises_empty_status,
        premises_result_failures: premises_summary
            .premises_issue_list
            .into_iter()
            .map(premises_failure_convert)
            .collect(),
    }
}

fn premises_cause_convert(premises_refusal: PremisesRefusal) -> PremisesCause {
    match premises_refusal {
        PremisesRefusal::PremisesRefusalOccupancy(premises_detail) => {
            PremisesCause::PremisesCauseOccupancy(premises_detail)
        }
        PremisesRefusal::PremisesRefusalUnavailability(premises_detail) => {
            PremisesCause::PremisesCauseUnavailability(premises_detail)
        }
        PremisesRefusal::PremisesRefusalInvalidity(premises_detail) => {
            PremisesCause::PremisesCauseInvalidity(premises_detail)
        }
    }
}

pub(super) fn preference_refusal_convert(
    preference_refusal: PreferenceFileRefusal,
) -> PreferenceRefusal {
    match preference_refusal {
        PreferenceFileRefusal::PreferenceFileIntegrity => {
            PreferenceRefusal::PreferenceRefusalIntegrity
        }
        PreferenceFileRefusal::PreferenceFileActivation => {
            PreferenceRefusal::PreferenceRefusalActivation
        }
        PreferenceFileRefusal::PreferenceFileValue => PreferenceRefusal::PreferenceRefusalValue,
        PreferenceFileRefusal::PreferenceFileConflict => {
            PreferenceRefusal::PreferenceRefusalConflict
        }
        PreferenceFileRefusal::PreferenceFileFailure(preference_detail) => {
            PreferenceRefusal::PreferenceRefusalFailure(preference_detail)
        }
        PreferenceFileRefusal::PreferenceFileOperation(premises_refusal) => {
            PreferenceRefusal::PreferenceRefusalOperation(premises_cause_convert(premises_refusal))
        }
        PreferenceFileRefusal::PreferenceFileStandstill => {
            PreferenceRefusal::PreferenceRefusalStandstill
        }
    }
}

pub(super) fn preference_cleanup_convert(
    preference_refusal: PreferenceCleanRefusal,
) -> PreferenceCleanupRefusal {
    match preference_refusal {
        PreferenceCleanRefusal::PreferenceCleanOperation(premises_refusal) => {
            PreferenceCleanupRefusal::PreferenceOperationRefusal(premises_cause_convert(
                premises_refusal,
            ))
        }
        PreferenceCleanRefusal::PreferenceCleanSetting(preference_file_refusal) => {
            PreferenceCleanupRefusal::PreferenceCleanupSetting(preference_refusal_convert(
                preference_file_refusal,
            ))
        }
    }
}

pub(super) fn preference_summary_convert(
    preference_summary: PreferenceFolderObservation,
) -> PreferenceWorkspaceSummary {
    let preference_reading = preference_summary.preference_folder_reading;
    PreferenceWorkspaceSummary {
        preference_workspace_reading: PreferenceWorkspaceReading {
            preference_requested_root: preference_reading.preference_requested_root,
            preference_workspace_default: preference_reading.preference_workspace_default,
            preference_effective_root: preference_reading.preference_effective_root,
            preference_apply_status: preference_reading.preference_apply_status,
            preference_default_status: preference_reading.preference_default_status,
        },
    }
}

pub(super) fn preference_startup_convert(
    preference_reading: PreferenceStartReading,
) -> PreferenceStartupReading {
    PreferenceStartupReading {
        preference_activation_result: preference_reading
            .preference_start_activation
            .map_err(preference_cleanup_convert),
        preference_startup_notes: preference_reading
            .preference_start_notes
            .into_iter()
            .map(preference_notice_convert)
            .collect(),
        preference_version: preference_state_convert(preference_reading.preference_start_state),
    }
}
