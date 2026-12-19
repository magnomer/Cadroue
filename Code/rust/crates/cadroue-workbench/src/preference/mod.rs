pub mod contract;
mod conversion;
mod course;
mod session;

use alloc::{string::String, vec::Vec};
use cadroue_application::depot::contract::{
    DepotStoredRevision, DepotStoredSnapshot, DepotTicket, DepotTransition,
};
use cadroue_application::{
    depot::contract::DepotContract, preference::contract::PreferenceContract as PreferenceUnit,
};

use crate::preference::contract::{
    PreferenceApplyResult, PreferenceCleanupRefusal, PreferenceCommitReading, PreferenceContract,
    PreferenceReadingNotice, PreferenceRefusal, PreferenceSnapshot, PreferenceStartupStatus,
    PreferenceVersion, PreferenceWorkspaceSummary, PremisesFailure, PremisesOutcome, PremisesVerb,
};

pub struct PreferenceSession {
    preference_storage: cadroue_application::preference::PreferenceEntrance,
    preference_depot: cadroue_application::depot::DepotEntrance,
    preference_state: session::PreferenceState,
}

pub struct PreferenceEntrance;

impl PreferenceEntrance {
    fn preference_workspace_load(
        &self,
        preference_session: &PreferenceSession,
    ) -> Result<(PreferenceWorkspaceSummary, DepotStoredSnapshot), PreferenceCleanupRefusal> {
        let preference_unit =
            PreferenceUnit::preference_workspace_read(&preference_session.preference_storage)
                .map_err(conversion::preference_cleanup_convert)?;
        let depot_snapshot =
            DepotContract::depot_snapshot_read(&preference_session.preference_depot)
                .map_err(conversion::depot_failure_convert)?;
        let preference_running = conversion::preference_running_check(&depot_snapshot, false);
        Ok((
            conversion::preference_summary_convert(preference_unit, preference_running),
            depot_snapshot,
        ))
    }

    fn preference_current_read(
        &self,
        preference_session: &PreferenceSession,
    ) -> Result<PreferenceVersion, PreferenceRefusal> {
        let preference_state = &preference_session.preference_state;
        if preference_state.preference_draft.is_some() {
            return preference_state
                .preference_current
                .clone()
                .ok_or(PreferenceRefusal::PreferenceRefusalAbsence);
        }
        let (preference_unit, _) =
            PreferenceUnit::preference_store_read(&preference_session.preference_storage)
                .map_err(conversion::preference_refusal_convert)?;
        Ok(conversion::preference_revision_convert(preference_unit))
    }

    fn preference_plan_apply(
        &self,
        preference_session: &mut PreferenceSession,
        preference_current: &PreferenceVersion,
        preference_candidate: &PreferenceSnapshot,
        preference_direct_flag: bool,
    ) -> Result<PreferenceCommitReading, PreferenceRefusal> {
        let Some(preference_kind) =
            course::preference_plan_build(preference_current, preference_candidate)
        else {
            return Ok(PreferenceCommitReading {
                preference_commit_alteration: false,
                preference_commit_result: None,
            });
        };
        let preference_revision = preference_current.preference_revision;
        let preference_unit_snapshot = conversion::preference_snapshot_build(preference_candidate);
        let (preference_version, preference_result) = match preference_kind {
            course::PreferenceApplyKind::PreferenceApplyStorage => course::preference_save_resolve(
                PreferenceUnit::preference_store_save(
                    &preference_session.preference_storage,
                    preference_revision,
                    &preference_unit_snapshot,
                )
                .map(conversion::preference_revision_convert)
                .map_err(conversion::preference_refusal_convert),
            )?,
            course::PreferenceApplyKind::PreferenceApplyActivation => {
                let depot_snapshot =
                    DepotContract::depot_snapshot_read(&preference_session.preference_depot)
                        .map_err(conversion::depot_refusal_convert)?;
                if conversion::preference_running_check(&depot_snapshot, false) {
                    return Err(PreferenceRefusal::PreferenceRefusalWork(String::new()));
                }
                let preference_outcome = PreferenceUnit::preference_workspace_move(
                    &preference_session.preference_storage,
                    preference_revision,
                    &preference_unit_snapshot,
                )
                .map(conversion::preference_activation_convert)
                .map_err(conversion::preference_refusal_convert)?;
                if matches!(
                    preference_outcome.1,
                    PreferenceApplyResult::PreferenceApplyCompletion
                ) {
                    DepotContract::depot_prepare(&preference_session.preference_depot)
                        .map_err(conversion::depot_refusal_convert)?;
                }
                preference_outcome
            }
        };
        Ok(session::preference_course_apply(
            &mut preference_session.preference_state,
            preference_version,
            preference_result,
            preference_direct_flag,
        ))
    }

    fn preference_tickets_remove(
        &self,
        preference_session: &PreferenceSession,
        mut preference_revision: DepotStoredRevision,
        preference_tickets: Vec<DepotTicket>,
    ) -> (usize, Vec<PremisesFailure>) {
        let (mut premises_removed_count, mut premises_result_failures) = (0usize, Vec::new());
        for mut preference_ticket in preference_tickets {
            preference_ticket.depot_revision = preference_revision;
            match DepotContract::depot_transition_apply(
                &preference_session.preference_depot,
                preference_ticket,
                DepotTransition::DepotRemovalAction,
            ) {
                Ok(preference_receipt) => {
                    preference_revision = preference_receipt.depot_ticket.depot_revision;
                    premises_removed_count += 1;
                }
                Err(depot_failure) => premises_result_failures.push(PremisesFailure {
                    premises_failure_entry: String::from("depot"),
                    premises_failure_reason: alloc::format!("{depot_failure:?}"),
                }),
            }
        }
        (premises_removed_count, premises_result_failures)
    }

    fn preference_startup_clear(
        &self,
        preference_session: &PreferenceSession,
        preference_snapshot: &PreferenceSnapshot,
        depot_snapshot: &mut Option<DepotStoredSnapshot>,
    ) {
        if !preference_snapshot.preference_cleanup_activity {
            return;
        }
        let Some(depot_current) = depot_snapshot.as_ref() else {
            return;
        };
        let Ok(preference_moment) =
            DepotContract::depot_moment_read(&preference_session.preference_depot)
        else {
            return;
        };
        let preference_tickets = course::preference_cleanup_select(
            depot_current,
            preference_moment,
            preference_snapshot.preference_cleanup_days,
        );
        if preference_tickets.is_empty() {
            return;
        }
        let (preference_count, _) = self.preference_tickets_remove(
            preference_session,
            depot_current.depot_revision,
            preference_tickets,
        );
        if preference_count > 0 {
            let preference_depot = &preference_session.preference_depot;
            if let Ok(depot_reading) = DepotContract::depot_snapshot_read(preference_depot) {
                *depot_snapshot = Some(depot_reading);
            }
        }
    }

    fn preference_maintenance_run(
        &self,
        preference_session: &PreferenceSession,
        premises_verb: PremisesVerb,
    ) -> Result<PremisesOutcome, PreferenceCleanupRefusal> {
        let depot_snapshot =
            DepotContract::depot_snapshot_read(&preference_session.preference_depot)
                .map_err(conversion::depot_failure_convert)?;
        if conversion::preference_running_check(
            &depot_snapshot,
            premises_verb == PremisesVerb::PremisesVerbRestoration,
        ) {
            return Err(PreferenceCleanupRefusal::PreferenceActiveWork);
        }
        if premises_verb == PremisesVerb::PremisesVerbRestoration {
            let preference_storage = &preference_session.preference_storage;
            let preference_verb = conversion::preference_verb_build(premises_verb);
            let premises_outcome =
                PreferenceUnit::preference_cleanup_run(preference_storage, preference_verb)
                    .map(conversion::premises_result_convert)
                    .map_err(conversion::preference_cleanup_convert)?;
            DepotContract::depot_prepare(&preference_session.preference_depot)
                .map_err(conversion::depot_failure_convert)?;
            return Ok(premises_outcome);
        }
        let (preference_tickets, premises_kept_base) =
            course::preference_records_clear(&depot_snapshot);
        let (premises_removed_count, premises_result_failures) = self.preference_tickets_remove(
            preference_session,
            depot_snapshot.depot_revision,
            preference_tickets,
        );
        let premises_kept_count = premises_kept_base + premises_result_failures.len();
        Ok(PremisesOutcome {
            premises_result_verb: premises_verb,
            premises_removed_count,
            premises_kept_count,
            premises_empty_status: premises_kept_count == 0,
            premises_result_failures,
        })
    }
}

macro_rules! preference_field_read {
    ($($fn_name:ident -> bool : $field:ident;)+) => {$(
        fn $fn_name(&self, preference_session: &PreferenceSession) -> bool {
            session::preference_active_read(&preference_session.preference_state).$field
        }
    )+};
    (@text $($fn_name:ident -> String : $field:ident;)+) => {$(
        fn $fn_name(&self, preference_session: &PreferenceSession) -> String {
            session::preference_active_read(&preference_session.preference_state).$field.clone()
        }
    )+};
    (@state $(fn $fn_name:ident($self_arg:ident $(, $arg:ident: $ty:ty)* $(,)?)
        -> $ret:ty => $body:expr;)+) => {$(
        fn $fn_name(&$self_arg $(, $arg: $ty)*) -> $ret { $body }
    )+};
}

impl PreferenceContract for PreferenceEntrance {
    preference_field_read! {
        @state
        fn preference_create(self,
            preference_storage: cadroue_application::preference::PreferenceEntrance,
            preference_depot: cadroue_application::depot::DepotEntrance) -> PreferenceSession =>
            PreferenceSession {
                preference_storage, preference_depot,
                preference_state: session::PreferenceState::default(),
            };
        fn preference_course_start(self, preference_session: &mut PreferenceSession)
            -> Result<bool, PreferenceRefusal> => {
            if preference_session.preference_state.preference_draft.is_some() {
                return Ok(false);
            }
            let preference_version = self.preference_current_read(preference_session)?;
            session::preference_draft_start(
                &mut preference_session.preference_state, preference_version);
            Ok(true)
        };
        fn preference_snapshot_read(self, preference_session: &PreferenceSession)
            -> Result<PreferenceSnapshot, PreferenceRefusal> =>
            session::preference_snapshot_resolve(
                &preference_session.preference_state,
                self.preference_current_read(preference_session));
        fn preference_draft_read(self, preference_session: &PreferenceSession)
            -> Result<PreferenceSnapshot, PreferenceRefusal> =>
            session::preference_draft_read(&preference_session.preference_state);
        fn preference_draft_set(self, preference_session: &mut PreferenceSession,
            preference_snapshot: PreferenceSnapshot) -> Result<bool, PreferenceRefusal> =>
            session::preference_draft_set(
                &mut preference_session.preference_state, preference_snapshot);
        fn preference_course_cancel(self, preference_session: &mut PreferenceSession)
            -> Result<(), PreferenceRefusal> =>
            session::preference_course_cancel(&mut preference_session.preference_state);
        fn preference_course_close(self, preference_session: &mut PreferenceSession) -> bool =>
            session::preference_course_close(&mut preference_session.preference_state);
        fn preference_course_commit(self, preference_session: &mut PreferenceSession)
            -> Result<PreferenceCommitReading, PreferenceRefusal> => {
            let preference_current =
                preference_session.preference_state.preference_current.clone()
                    .ok_or(PreferenceRefusal::PreferenceRefusalAbsence)?;
            let preference_candidate =
                session::preference_draft_read(&preference_session.preference_state)?;
            self.preference_plan_apply(
                preference_session, &preference_current, &preference_candidate, false)
        };
        fn preference_workspace_read(self, preference_session: &PreferenceSession)
            -> Result<PreferenceWorkspaceSummary, PreferenceCleanupRefusal> =>
            self.preference_workspace_load(preference_session)
                .map(|(preference_summary, _)| preference_summary);
        fn preference_cleanup_run(self, preference_session: &PreferenceSession,
            premises_verb: PremisesVerb) -> Result<PremisesOutcome, PreferenceCleanupRefusal> =>
            match premises_verb {
                PremisesVerb::PremisesVerbDeletion => PreferenceUnit::preference_cleanup_run(
                    &preference_session.preference_storage,
                    conversion::preference_verb_build(premises_verb))
                    .map(conversion::premises_result_convert)
                    .map_err(conversion::preference_cleanup_convert),
                PremisesVerb::PremisesVerbClearance | PremisesVerb::PremisesVerbRestoration =>
                    self.preference_maintenance_run(preference_session, premises_verb),
            };
        fn preference_developer_toggle(self, preference_session: &mut PreferenceSession)
            -> Result<(bool, PreferenceCommitReading), PreferenceRefusal> => {
            let preference_current = self.preference_current_read(preference_session)?;
            let preference_flag = preference_current.preference_snapshot.preference_developer_mode;
            let preference_allowance = session::preference_developer_check(
                &preference_session.preference_state, preference_current.preference_revision);
            match course::preference_developer_prepare(&preference_current, preference_allowance) {
                Ok(preference_candidate) => Ok(course::preference_developer_resolve(
                    preference_flag,
                    self.preference_plan_apply(
                        preference_session, &preference_current, &preference_candidate, true)?,
                )),
                Err(preference_conflict) => Ok((preference_flag, preference_conflict)),
            }
        };
        fn preference_direct_save(self, preference_session: &mut PreferenceSession,
            preference_snapshot: PreferenceSnapshot)
            -> Result<PreferenceCommitReading, PreferenceRefusal> => {
            let preference_current = self.preference_current_read(preference_session)?;
            match course::preference_direct_prepare(&preference_current, preference_snapshot) {
                Ok(preference_candidate) => self.preference_plan_apply(
                    preference_session, &preference_current, &preference_candidate, true),
                Err(preference_conflict) => Ok(preference_conflict),
            }
        };
        fn preference_relocation_check(self, preference_session: &PreferenceSession) -> bool =>
            session::preference_relocation_check(&preference_session.preference_state);
        fn preference_notice_remove(self, preference_session: &mut PreferenceSession)
            -> Vec<PreferenceReadingNotice> =>
            session::preference_notice_remove(&mut preference_session.preference_state);
    }

    fn preference_startup_run(
        &self,
        preference_session: &mut PreferenceSession,
    ) -> Result<(PreferenceStartupStatus, Option<DepotStoredSnapshot>), PreferenceRefusal> {
        session::preference_startup_start(&mut preference_session.preference_state)?;
        let (mut depot_snapshot, mut preference_version) = (None, None);
        let preference_result =
            PreferenceUnit::preference_startup_run(&preference_session.preference_storage)
                .map_err(conversion::preference_refusal_convert)
                .map(|preference_unit_reading| {
                    session::preference_notice_record(
                        &mut preference_session.preference_state,
                        conversion::preference_notice_convert(
                            preference_unit_reading.preference_startup_notes,
                        ),
                    );
                    preference_version = Some(conversion::preference_revision_convert(
                        preference_unit_reading.preference_version,
                    ));
                    preference_unit_reading
                        .preference_activation_result
                        .map_err(conversion::preference_cleanup_convert)?;
                    DepotContract::depot_prepare(&preference_session.preference_depot)
                        .map_err(conversion::depot_failure_convert)?;
                    let (preference_summary, preference_observation) =
                        self.preference_workspace_load(preference_session)?;
                    depot_snapshot = Some(preference_observation);
                    Ok(preference_summary)
                });
        let preference_status = session::preference_startup_finish(
            &mut preference_session.preference_state,
            preference_result,
        );
        if let Some(preference_version) = preference_version {
            self.preference_startup_clear(
                preference_session,
                &preference_version.preference_snapshot,
                &mut depot_snapshot,
            );
            preference_session.preference_state.preference_current = Some(preference_version);
        }
        Ok((preference_status, depot_snapshot))
    }

    preference_field_read! {
        preference_relay_read -> bool : preference_relay_emptying;
        preference_overlap_read -> bool : preference_overlap_allowance;
        preference_verbosity_read -> bool : preference_verbosity;
    }
    preference_field_read! {
        @text
        preference_media_read -> String : preference_media_folder;
        preference_frame_read -> String : preference_frame_level;
    }
}
