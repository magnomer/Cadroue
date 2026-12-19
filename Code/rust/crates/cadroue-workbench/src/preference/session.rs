use alloc::vec::Vec;

use crate::preference::contract::{
    PreferenceApplyResult, PreferenceCleanupRefusal, PreferenceCommitReading,
    PreferenceReadingNotice, PreferenceRefusal, PreferenceSnapshot, PreferenceStartupStatus,
    PreferenceVersion, PreferenceWorkspaceSummary,
};

#[derive(Default)]
pub(super) struct PreferenceState {
    pub(super) preference_draft: Option<PreferenceSnapshot>,
    pub(super) preference_current: Option<PreferenceVersion>,
    preference_observed_revision: core::cell::Cell<Option<u64>>,
    preference_startup_state: PreferenceStartupStatus,
    preference_notice_list: Vec<PreferenceReadingNotice>,
    preference_default: PreferenceSnapshot,
}

pub(super) fn preference_snapshot_resolve(
    preference_state: &PreferenceState,
    preference_observation: Result<PreferenceVersion, PreferenceRefusal>,
) -> Result<PreferenceSnapshot, PreferenceRefusal> {
    preference_state.preference_observed_revision.set(
        preference_observation
            .as_ref()
            .ok()
            .map(|preference_version| preference_version.preference_revision),
    );
    preference_observation
        .map(|preference_version| preference_version.preference_snapshot)
        .or_else(|preference_refusal| {
            preference_state
                .preference_current
                .as_ref()
                .map(|preference_version| preference_version.preference_snapshot.clone())
                .ok_or(preference_refusal)
        })
}

pub(super) fn preference_developer_check(
    preference_state: &PreferenceState,
    preference_revision: u64,
) -> bool {
    preference_state
        .preference_observed_revision
        .replace(Some(preference_revision))
        == Some(preference_revision)
}

fn preference_independent_sync(
    preference_draft: &mut PreferenceSnapshot,
    preference_current: &PreferenceSnapshot,
) {
    preference_draft.preference_developer_mode = preference_current.preference_developer_mode;
    preference_draft.preference_verbosity = preference_current.preference_verbosity;
    preference_draft.preference_auto_activity = preference_current.preference_auto_activity;
    preference_draft.preference_list_sharing = preference_current.preference_list_sharing;
}

pub(super) fn preference_draft_start(
    preference_session: &mut PreferenceState,
    preference_version: PreferenceVersion,
) {
    preference_session.preference_draft = Some(preference_version.preference_snapshot.clone());
    preference_session.preference_current = Some(preference_version);
}

pub(super) fn preference_draft_read(
    preference_session: &PreferenceState,
) -> Result<PreferenceSnapshot, PreferenceRefusal> {
    preference_session
        .preference_draft
        .clone()
        .ok_or(PreferenceRefusal::PreferenceRefusalAbsence)
}

pub(super) fn preference_draft_set(
    preference_session: &mut PreferenceState,
    preference_snapshot: PreferenceSnapshot,
) -> Result<bool, PreferenceRefusal> {
    let preference_draft = preference_session
        .preference_draft
        .as_mut()
        .ok_or(PreferenceRefusal::PreferenceRefusalAbsence)?;
    let mut preference_snapshot = super::course::preference_snapshot_clamp(preference_snapshot);
    preference_independent_sync(&mut preference_snapshot, preference_draft);
    let preference_alteration = *preference_draft != preference_snapshot;
    *preference_draft = preference_snapshot;
    Ok(preference_alteration)
}

pub(super) fn preference_course_cancel(
    preference_session: &mut PreferenceState,
) -> Result<(), PreferenceRefusal> {
    preference_session
        .preference_draft
        .take()
        .map(|_| ())
        .ok_or(PreferenceRefusal::PreferenceRefusalAbsence)
}

pub(super) fn preference_course_close(preference_session: &mut PreferenceState) -> bool {
    preference_session.preference_draft.take().is_some()
}

pub(super) fn preference_course_apply(
    preference_session: &mut PreferenceState,
    preference_version: Option<PreferenceVersion>,
    preference_result: PreferenceApplyResult,
    preference_direct_flag: bool,
) -> PreferenceCommitReading {
    let preference_commit_alteration = preference_version.is_some();
    if let Some(preference_version) = preference_version {
        if let Some(preference_draft) = preference_session.preference_draft.as_mut() {
            if preference_direct_flag {
                preference_independent_sync(
                    preference_draft,
                    &preference_version.preference_snapshot,
                );
            } else {
                preference_draft.clone_from(&preference_version.preference_snapshot);
            }
        }
        preference_session
            .preference_observed_revision
            .set(Some(preference_version.preference_revision));
        preference_session.preference_current = Some(preference_version);
    }
    PreferenceCommitReading {
        preference_commit_alteration,
        preference_commit_result: Some(preference_result),
    }
}

pub(super) fn preference_startup_start(
    preference_session: &mut PreferenceState,
) -> Result<(), PreferenceRefusal> {
    if !matches!(
        preference_session.preference_startup_state,
        PreferenceStartupStatus::PreferenceStartupAbsence
    ) {
        return Err(PreferenceRefusal::PreferenceRefusalRepetition);
    }
    preference_session.preference_startup_state =
        PreferenceStartupStatus::PreferenceStartupDeferral;
    Ok(())
}

pub(super) fn preference_startup_finish(
    preference_session: &mut PreferenceState,
    preference_result: Result<
        Result<PreferenceWorkspaceSummary, PreferenceCleanupRefusal>,
        PreferenceRefusal,
    >,
) -> PreferenceStartupStatus {
    let preference_status = match preference_result {
        Err(preference_refusal) => {
            PreferenceStartupStatus::PreferenceStartupRefusal(preference_refusal)
        }
        Ok(Ok(preference_workspace)) => {
            PreferenceStartupStatus::PreferenceStartupAcceptance(preference_workspace)
        }
        Ok(Err(preference_refusal)) => {
            PreferenceStartupStatus::PreferenceObservationRefusal(preference_refusal)
        }
    };
    preference_session.preference_startup_state = preference_status.clone();
    preference_status
}

pub(super) fn preference_notice_record(
    preference_session: &mut PreferenceState,
    preference_notice_list: Vec<PreferenceReadingNotice>,
) {
    preference_session.preference_notice_list = preference_notice_list;
}

pub(super) fn preference_notice_remove(
    preference_session: &mut PreferenceState,
) -> Vec<PreferenceReadingNotice> {
    core::mem::take(&mut preference_session.preference_notice_list)
}

pub(super) fn preference_active_read(preference_session: &PreferenceState) -> &PreferenceSnapshot {
    match &preference_session.preference_current {
        Some(preference_version) => &preference_version.preference_snapshot,
        None => &preference_session.preference_default,
    }
}

pub(super) fn preference_relocation_check(preference_session: &PreferenceState) -> bool {
    match (
        &preference_session.preference_current,
        &preference_session.preference_draft,
    ) {
        (Some(preference_current), Some(preference_draft)) => {
            preference_draft.preference_workspace_folder
                != preference_current
                    .preference_snapshot
                    .preference_workspace_folder
        }
        _ => false,
    }
}
