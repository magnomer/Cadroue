use alloc::vec::Vec;

use cadroue_domain::preference::contract as domain_preference;

use super::contract::{
    PreferenceActivationReading, PreferenceCleanupRefusal, PreferenceReadingNotice,
    PreferenceRefusal, PreferenceSnapshot, PreferenceStartupReading, PreferenceVersion,
    PreferenceWorkspaceReading, PreferenceWorkspaceSummary, PremisesCause, PremisesFailure,
    PremisesOutcome, PremisesVerb,
};

pub(super) fn preference_snapshot_build(
    preference_snapshot: &PreferenceSnapshot,
) -> domain_preference::PreferenceSnapshot {
    domain_preference::PreferenceSnapshot {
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

pub(super) fn preference_snapshot_convert(
    preference_snapshot: domain_preference::PreferenceSnapshot,
) -> PreferenceSnapshot {
    PreferenceSnapshot {
        preference_confirmation: preference_snapshot.preference_confirmation,
        preference_relay_emptying: preference_snapshot.preference_relay_emptying,
        preference_verbosity: preference_snapshot.preference_verbosity,
        preference_workspace_storage: preference_snapshot.preference_workspace_storage,
        preference_overlap_allowance: preference_snapshot.preference_overlap_allowance,
        preference_failure_suspension: preference_snapshot.preference_failure_suspension,
        preference_format_level: preference_snapshot.preference_format_level,
        preference_frame_level: preference_snapshot.preference_frame_level,
        preference_wave_level: preference_snapshot.preference_wave_level,
        preference_auto_activity: preference_snapshot.preference_auto_activity,
        preference_cleanup_activity: preference_snapshot.preference_cleanup_activity,
        preference_cleanup_days: preference_snapshot.preference_cleanup_days,
        preference_media_folder: preference_snapshot.preference_media_folder,
        preference_list_sharing: preference_snapshot.preference_list_sharing,
        preference_workspace_folder: preference_snapshot.preference_workspace_folder,
        preference_layout_mode: preference_snapshot.preference_layout_mode,
        preference_wheel_mode: preference_snapshot.preference_wheel_mode,
        preference_drag_mode: preference_snapshot.preference_drag_mode,
        preference_developer_mode: preference_snapshot.preference_developer_mode,
        preference_language: preference_snapshot.preference_language,
        preference_startup_mode: preference_snapshot.preference_startup_mode,
        preference_startup_tabs: preference_snapshot.preference_startup_tabs,
        preference_media_status: preference_snapshot.preference_media_status,
        preference_autoplay: preference_snapshot.preference_autoplay,
        preference_volume_mode: preference_snapshot.preference_volume_mode,
        preference_volume_default: preference_snapshot.preference_volume_default,
        preference_preview_engine: preference_snapshot.preference_preview_engine,
        preference_timeline_order: preference_snapshot.preference_timeline_order,
        preference_frame_pixels: preference_snapshot.preference_frame_pixels,
        preference_frame_delay: preference_snapshot.preference_frame_delay,
        preference_wave_default: preference_snapshot.preference_wave_default,
        preference_section_palette: preference_snapshot.preference_section_palette,
        preference_retry_status: preference_snapshot.preference_retry_status,
        preference_retry_maximum: preference_snapshot.preference_retry_maximum,
    }
}

pub(super) fn preference_revision_convert(
    preference_version: domain_preference::PreferenceVersion,
) -> PreferenceVersion {
    PreferenceVersion {
        preference_revision: preference_version.preference_revision,
        preference_snapshot: preference_snapshot_convert(preference_version.preference_snapshot),
    }
}

pub(super) fn preference_activation_convert(
    preference_reading: domain_preference::PreferenceActivationReading,
) -> PreferenceActivationReading {
    use domain_preference::PreferenceActivationReading as DomainActivation;
    match preference_reading {
        DomainActivation::PreferenceActivationAcceptance(preference_version) => {
            PreferenceActivationReading::PreferenceActivationAcceptance(
                preference_revision_convert(preference_version),
            )
        }
        DomainActivation::PreferenceActivationOccupancy(preference_detail) => {
            PreferenceActivationReading::PreferenceActivationOccupancy(preference_detail)
        }
        DomainActivation::PreferenceActivationConflict => {
            PreferenceActivationReading::PreferenceActivationConflict
        }
    }
}

pub(super) fn preference_notice_convert(
    preference_notice: domain_preference::PreferenceReadingNotice,
) -> PreferenceReadingNotice {
    use domain_preference::PreferenceReadingNotice as DomainNotice;
    match preference_notice {
        DomainNotice::PreferenceAdjustmentNotice(preference_detail) => {
            PreferenceReadingNotice::PreferenceAdjustmentNotice(preference_detail)
        }
    }
}

pub(super) fn premises_verb_build(premises_verb: PremisesVerb) -> domain_preference::PremisesVerb {
    match premises_verb {
        PremisesVerb::PremisesVerbClearance => {
            domain_preference::PremisesVerb::PremisesVerbClearance
        }
        PremisesVerb::PremisesVerbRestoration => {
            domain_preference::PremisesVerb::PremisesVerbRestoration
        }
        PremisesVerb::PremisesVerbDeletion => domain_preference::PremisesVerb::PremisesVerbDeletion,
    }
}

pub(super) fn premises_verb_convert(
    premises_verb: domain_preference::PremisesVerb,
) -> PremisesVerb {
    match premises_verb {
        domain_preference::PremisesVerb::PremisesVerbClearance => {
            PremisesVerb::PremisesVerbClearance
        }
        domain_preference::PremisesVerb::PremisesVerbRestoration => {
            PremisesVerb::PremisesVerbRestoration
        }
        domain_preference::PremisesVerb::PremisesVerbDeletion => PremisesVerb::PremisesVerbDeletion,
    }
}

fn premises_failure_convert(
    premises_failure: domain_preference::PremisesFailure,
) -> PremisesFailure {
    PremisesFailure {
        premises_failure_entry: premises_failure.premises_failure_entry,
        premises_failure_reason: premises_failure.premises_failure_reason,
    }
}

pub(super) fn premises_result_convert(
    premises_outcome: domain_preference::PremisesOutcome,
) -> PremisesOutcome {
    PremisesOutcome {
        premises_result_verb: premises_verb_convert(premises_outcome.premises_result_verb),
        premises_removed_count: premises_outcome.premises_removed_count,
        premises_kept_count: premises_outcome.premises_kept_count,
        premises_empty_status: premises_outcome.premises_empty_status,
        premises_result_failures: premises_outcome
            .premises_result_failures
            .into_iter()
            .map(premises_failure_convert)
            .collect(),
    }
}

fn premises_cause_convert(premises_cause: domain_preference::PremisesCause) -> PremisesCause {
    use domain_preference::PremisesCause as DomainCause;
    match premises_cause {
        DomainCause::PremisesCauseOccupancy(premises_detail) => {
            PremisesCause::PremisesCauseOccupancy(premises_detail)
        }
        DomainCause::PremisesCauseUnavailability(premises_detail) => {
            PremisesCause::PremisesCauseUnavailability(premises_detail)
        }
        DomainCause::PremisesCauseInvalidity(premises_detail) => {
            PremisesCause::PremisesCauseInvalidity(premises_detail)
        }
    }
}

pub(super) fn preference_refusal_convert(
    preference_refusal: domain_preference::PreferenceRefusal,
) -> PreferenceRefusal {
    use domain_preference::PreferenceRefusal as DomainRefusal;
    match preference_refusal {
        DomainRefusal::PreferenceRefusalIntegrity => PreferenceRefusal::PreferenceRefusalIntegrity,
        DomainRefusal::PreferenceRefusalActivation => {
            PreferenceRefusal::PreferenceRefusalActivation
        }
        DomainRefusal::PreferenceRefusalValue => PreferenceRefusal::PreferenceRefusalValue,
        DomainRefusal::PreferenceRefusalConflict => PreferenceRefusal::PreferenceRefusalConflict,
        DomainRefusal::PreferenceRefusalFailure(preference_detail) => {
            PreferenceRefusal::PreferenceRefusalFailure(preference_detail)
        }
        DomainRefusal::PreferenceRefusalOperation(premises_cause) => {
            PreferenceRefusal::PreferenceRefusalOperation(premises_cause_convert(premises_cause))
        }
        DomainRefusal::PreferenceRefusalStandstill => {
            PreferenceRefusal::PreferenceRefusalStandstill
        }
    }
}

pub(super) fn preference_cleanup_convert(
    preference_refusal: domain_preference::PreferenceCleanupRefusal,
) -> PreferenceCleanupRefusal {
    use domain_preference::PreferenceCleanupRefusal as DomainCleanup;
    match preference_refusal {
        DomainCleanup::PreferenceOperationRefusal(premises_cause) => {
            PreferenceCleanupRefusal::PreferenceOperationRefusal(premises_cause_convert(
                premises_cause,
            ))
        }
        DomainCleanup::PreferenceCleanupSetting(preference_setting) => {
            PreferenceCleanupRefusal::PreferenceCleanupSetting(preference_refusal_convert(
                preference_setting,
            ))
        }
    }
}

pub(super) fn preference_summary_convert(
    preference_summary: domain_preference::PreferenceWorkspaceSummary,
) -> PreferenceWorkspaceSummary {
    PreferenceWorkspaceSummary {
        preference_workspace_reading: PreferenceWorkspaceReading {
            preference_requested_root: preference_summary
                .preference_workspace_reading
                .preference_requested_root,
            preference_workspace_default: preference_summary
                .preference_workspace_reading
                .preference_workspace_default,
            preference_effective_root: preference_summary
                .preference_workspace_reading
                .preference_effective_root,
            preference_apply_status: preference_summary
                .preference_workspace_reading
                .preference_apply_status,
            preference_default_status: preference_summary
                .preference_workspace_reading
                .preference_default_status,
        },
    }
}

pub(super) fn preference_startup_convert(
    preference_startup: domain_preference::PreferenceStartupReading,
) -> PreferenceStartupReading {
    let preference_startup_notes: Vec<PreferenceReadingNotice> = preference_startup
        .preference_startup_notes
        .into_iter()
        .map(preference_notice_convert)
        .collect();
    PreferenceStartupReading {
        preference_activation_result: preference_startup
            .preference_activation_result
            .map_err(preference_cleanup_convert),
        preference_startup_notes,
        preference_version: preference_revision_convert(preference_startup.preference_version),
    }
}
