use alloc::{string::String, vec::Vec};
use cadroue_application::depot::contract::{DepotFailure, DepotStoredSnapshot};
use cadroue_application::preference::contract;
use cadroue_application::wharf::contract::WharfState;

use crate::preference::contract::{
    PreferenceApplyResult, PreferenceCleanupRefusal, PreferenceReadingNotice, PreferenceRefusal,
    PreferenceSnapshot, PreferenceVersion, PreferenceWorkspaceReading, PreferenceWorkspaceSummary,
    PremisesCause, PremisesFailure, PremisesOutcome, PremisesVerb,
};

pub(super) fn preference_snapshot_convert(
    preference_unit_snapshot: contract::PreferenceSnapshot,
) -> PreferenceSnapshot {
    super::course::preference_snapshot_clamp(PreferenceSnapshot {
        preference_confirmation: preference_unit_snapshot.preference_confirmation,
        preference_relay_emptying: preference_unit_snapshot.preference_relay_emptying,
        preference_verbosity: preference_unit_snapshot.preference_verbosity,
        preference_workspace_storage: preference_unit_snapshot.preference_workspace_storage,
        preference_overlap_allowance: preference_unit_snapshot.preference_overlap_allowance,
        preference_failure_suspension: preference_unit_snapshot.preference_failure_suspension,
        preference_format_level: preference_unit_snapshot.preference_format_level,
        preference_frame_level: preference_unit_snapshot.preference_frame_level,
        preference_wave_level: preference_unit_snapshot.preference_wave_level,
        preference_auto_activity: preference_unit_snapshot.preference_auto_activity,
        preference_cleanup_activity: preference_unit_snapshot.preference_cleanup_activity,
        preference_cleanup_days: preference_unit_snapshot.preference_cleanup_days,
        preference_media_folder: preference_unit_snapshot.preference_media_folder,
        preference_list_sharing: preference_unit_snapshot.preference_list_sharing,
        preference_workspace_folder: preference_unit_snapshot.preference_workspace_folder,
        preference_layout_mode: preference_unit_snapshot.preference_layout_mode,
        preference_wheel_mode: preference_unit_snapshot.preference_wheel_mode,
        preference_drag_mode: preference_unit_snapshot.preference_drag_mode,
        preference_developer_mode: preference_unit_snapshot.preference_developer_mode,
        preference_language: preference_unit_snapshot.preference_language,
        preference_startup_mode: preference_unit_snapshot.preference_startup_mode,
        preference_startup_tabs: preference_unit_snapshot.preference_startup_tabs,
        preference_media_status: preference_unit_snapshot.preference_media_status,
        preference_autoplay: preference_unit_snapshot.preference_autoplay,
        preference_volume_mode: preference_unit_snapshot.preference_volume_mode,
        preference_volume_default: preference_unit_snapshot.preference_volume_default,
        preference_preview_engine: preference_unit_snapshot.preference_preview_engine,
        preference_timeline_order: preference_unit_snapshot.preference_timeline_order,
        preference_frame_pixels: preference_unit_snapshot.preference_frame_pixels,
        preference_frame_delay: preference_unit_snapshot.preference_frame_delay,
        preference_wave_default: preference_unit_snapshot.preference_wave_default,
        preference_section_palette: preference_unit_snapshot.preference_section_palette,
        preference_retry_status: preference_unit_snapshot.preference_retry_status,
        preference_retry_maximum: preference_unit_snapshot.preference_retry_maximum,
    })
}

pub(super) fn preference_snapshot_build(
    preference_snapshot: &PreferenceSnapshot,
) -> contract::PreferenceSnapshot {
    contract::PreferenceSnapshot {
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

pub(super) fn preference_revision_convert(
    preference_unit_revision: contract::PreferenceVersion,
) -> PreferenceVersion {
    PreferenceVersion {
        preference_revision: preference_unit_revision.preference_revision,
        preference_snapshot: preference_snapshot_convert(
            preference_unit_revision.preference_snapshot,
        ),
    }
}

pub(super) fn preference_activation_convert(
    preference_unit_reading: contract::PreferenceActivationReading,
) -> (Option<PreferenceVersion>, PreferenceApplyResult) {
    use contract::PreferenceActivationReading::*;
    match preference_unit_reading {
        PreferenceActivationAcceptance(preference_unit_revision) => (
            Some(preference_revision_convert(preference_unit_revision)),
            PreferenceApplyResult::PreferenceApplyCompletion,
        ),
        PreferenceActivationOccupancy(preference_root) => (
            None,
            PreferenceApplyResult::PreferenceApplyOccupancy(preference_root),
        ),
        PreferenceActivationConflict => (None, PreferenceApplyResult::PreferenceApplyConflict),
    }
}

pub(super) fn preference_verb_build(premises_verb: PremisesVerb) -> contract::PremisesVerb {
    match premises_verb {
        PremisesVerb::PremisesVerbClearance => contract::PremisesVerb::PremisesVerbClearance,
        PremisesVerb::PremisesVerbRestoration => contract::PremisesVerb::PremisesVerbRestoration,
        PremisesVerb::PremisesVerbDeletion => contract::PremisesVerb::PremisesVerbDeletion,
    }
}

pub(super) fn premises_result_convert(
    premises_unit_result: contract::PremisesOutcome,
) -> PremisesOutcome {
    PremisesOutcome {
        premises_result_verb: match premises_unit_result.premises_result_verb {
            contract::PremisesVerb::PremisesVerbClearance => PremisesVerb::PremisesVerbClearance,
            contract::PremisesVerb::PremisesVerbRestoration => {
                PremisesVerb::PremisesVerbRestoration
            }
            contract::PremisesVerb::PremisesVerbDeletion => PremisesVerb::PremisesVerbDeletion,
        },
        premises_removed_count: premises_unit_result.premises_removed_count,
        premises_kept_count: premises_unit_result.premises_kept_count,
        premises_empty_status: premises_unit_result.premises_empty_status,
        premises_result_failures: premises_unit_result
            .premises_result_failures
            .into_iter()
            .map(|premises_failure| PremisesFailure {
                premises_failure_entry: premises_failure.premises_failure_entry,
                premises_failure_reason: premises_failure.premises_failure_reason,
            })
            .collect(),
    }
}

pub(super) fn preference_refusal_convert(
    preference_unit_refusal: contract::PreferenceRefusal,
) -> PreferenceRefusal {
    use contract::PreferenceRefusal::*;
    match preference_unit_refusal {
        PreferenceRefusalIntegrity => PreferenceRefusal::PreferenceRefusalIntegrity,
        PreferenceRefusalActivation => PreferenceRefusal::PreferenceRefusalActivation,
        PreferenceRefusalValue => PreferenceRefusal::PreferenceRefusalValue,
        PreferenceRefusalConflict => PreferenceRefusal::PreferenceRefusalConflict,
        PreferenceRefusalFailure(preference_detail) => {
            PreferenceRefusal::PreferenceRefusalFailure(preference_detail)
        }
        PreferenceRefusalOperation(premises_cause) => {
            PreferenceRefusal::PreferenceRefusalOperation(preference_cause_convert(premises_cause))
        }
        PreferenceRefusalStandstill => PreferenceRefusal::PreferenceRefusalStandstill,
    }
}

pub(super) fn preference_cleanup_convert(
    preference_unit_cleanup: contract::PreferenceCleanupRefusal,
) -> PreferenceCleanupRefusal {
    use contract::PreferenceCleanupRefusal::*;
    match preference_unit_cleanup {
        PreferenceOperationRefusal(premises_cause) => {
            PreferenceCleanupRefusal::PreferenceOperationRefusal(preference_cause_convert(
                premises_cause,
            ))
        }
        PreferenceCleanupSetting(preference_unit_refusal) => {
            PreferenceCleanupRefusal::PreferenceCleanupSetting(preference_refusal_convert(
                preference_unit_refusal,
            ))
        }
    }
}

pub(super) fn preference_summary_convert(
    preference_unit_summary: contract::PreferenceWorkspaceSummary,
    preference_workspace_running: bool,
) -> PreferenceWorkspaceSummary {
    let preference_reading = preference_unit_summary.preference_workspace_reading;
    PreferenceWorkspaceSummary {
        preference_workspace_reading: PreferenceWorkspaceReading {
            preference_requested_root: preference_reading.preference_requested_root,
            preference_workspace_default: preference_reading.preference_workspace_default,
            preference_effective_root: preference_reading.preference_effective_root,
            preference_apply_status: preference_reading.preference_apply_status,
            preference_default_status: preference_reading.preference_default_status,
        },
        preference_workspace_running,
    }
}

pub(super) fn depot_failure_convert(depot_failure: DepotFailure) -> PreferenceCleanupRefusal {
    PreferenceCleanupRefusal::PreferenceOperationRefusal(depot_cause_convert(depot_failure))
}

pub(super) fn depot_refusal_convert(depot_failure: DepotFailure) -> PreferenceRefusal {
    PreferenceRefusal::PreferenceRefusalOperation(depot_cause_convert(depot_failure))
}

fn depot_cause_convert(depot_failure: DepotFailure) -> PremisesCause {
    match depot_failure {
        DepotFailure::DepotConflict => {
            PremisesCause::PremisesCauseOccupancy(String::from("queue store conflict"))
        }
        DepotFailure::DepotCorruption => {
            PremisesCause::PremisesCauseInvalidity(String::from("queue store corrupt"))
        }
        DepotFailure::DepotUnavailability => {
            PremisesCause::PremisesCauseUnavailability(String::from("queue store unavailable"))
        }
        DepotFailure::DepotUncertainty => {
            PremisesCause::PremisesCauseFailure(String::from("queue store uncertain"))
        }
        DepotFailure::DepotExhaustion => {
            PremisesCause::PremisesCauseFailure(String::from("queue store exhausted"))
        }
        DepotFailure::DepotRefusal => {
            PremisesCause::PremisesCauseFailure(String::from("queue store refused"))
        }
    }
}

pub(super) fn preference_running_check(
    depot_snapshot: &DepotStoredSnapshot,
    preference_pending_flag: bool,
) -> bool {
    depot_snapshot.depot_list.iter().any(|depot_entry| {
        let wharf_state = depot_entry.depot_item.wharf_run_state.wharf_state;
        wharf_state == WharfState::WharfStateRunning
            || (preference_pending_flag && wharf_state == WharfState::WharfPendingState)
    })
}

pub(super) fn preference_notice_convert(
    preference_notice_list: Vec<contract::PreferenceReadingNotice>,
) -> Vec<PreferenceReadingNotice> {
    use contract::PreferenceReadingNotice::*;
    preference_notice_list
        .into_iter()
        .map(|preference_notice| match preference_notice {
            PreferenceAdjustmentNotice(preference_detail) => {
                PreferenceReadingNotice::PreferenceAdjustmentNotice(preference_detail)
            }
        })
        .collect()
}

fn preference_cause_convert(premises_cause: contract::PremisesCause) -> PremisesCause {
    use contract::PremisesCause::*;
    match premises_cause {
        PremisesCauseOccupancy(preference_detail) => {
            PremisesCause::PremisesCauseOccupancy(preference_detail)
        }
        PremisesCauseUnavailability(preference_detail) => {
            PremisesCause::PremisesCauseUnavailability(preference_detail)
        }
        PremisesCauseInvalidity(preference_detail) => {
            PremisesCause::PremisesCauseInvalidity(preference_detail)
        }
    }
}
