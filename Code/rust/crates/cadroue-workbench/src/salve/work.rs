use alloc::{string::String, sync::Arc, vec::Vec};
use cadroue_application::marshal::contract::MarshalToken;
use core::sync::atomic::AtomicBool;

use super::contract::{SalveAdmission, SalvePlan};
use super::session::{self, SalveActiveWork, SalveOutcome, SalvePendingEntry, SalveSeal, SalveTab};
use super::{course, plan, retention};

enum SalveAdmissionState {
    SalveAdmissionRetirement,
    SalveAdmissionContinuation,
    SalveAdmissionOpening(SalveAdmission),
}

fn salve_source_apply(
    salve_entry: &mut SalveTab,
    salve_admission: Option<SalveAdmission>,
    salve_guard: Option<bool>,
    salve_paths: Option<Vec<String>>,
) -> SalveAdmissionState {
    if let Some(salve_flag) = salve_guard {
        salve_entry.salve_tab_guard = salve_flag;
    }
    if let Some(salve_list) = salve_paths {
        salve_entry.salve_tab_paths = salve_list;
    }
    let Some(salve_admission) = salve_admission else {
        salve_entry.salve_tab_source = None;
        salve_entry.salve_tab_restriction = false;
        salve_entry.salve_tab_admission = None;
        salve_entry.salve_tab_authority = None;
        session::salve_binding_clear(salve_entry);
        return SalveAdmissionState::SalveAdmissionRetirement;
    };
    if salve_entry.salve_tab_removal == Some(salve_admission.salve_admission_opening) {
        return SalveAdmissionState::SalveAdmissionContinuation;
    }
    salve_entry.salve_tab_restriction = salve_admission.salve_admission_restriction;
    salve_entry.salve_tab_authority = salve_admission.salve_admission_authority;
    salve_entry.salve_tab_source = Some((
        salve_admission.salve_admission_path.clone(),
        salve_admission.salve_admission_duration,
    ));
    if salve_entry.salve_tab_admission == Some(salve_admission.salve_admission_opening) {
        return SalveAdmissionState::SalveAdmissionContinuation;
    }
    salve_entry.salve_tab_admission = Some(salve_admission.salve_admission_opening);
    SalveAdmissionState::SalveAdmissionOpening(salve_admission)
}

pub(super) fn salve_removal_reset(salve_entry: &mut SalveTab, salve_absence: bool) {
    if !salve_absence {
        return;
    }
    if let Some(salve_binding) = session::salve_binding_read(salve_entry) {
        salve_entry.salve_tab_removal = Some(salve_binding.salve_binding_opening);
    }
    salve_entry.salve_tab_admission = None;
    session::salve_binding_clear(salve_entry);
}

pub(super) fn salve_source_update(
    salve_entry: &mut SalveTab,
    salve_admission: Option<SalveAdmission>,
    salve_guard: Option<bool>,
    salve_paths: Option<Vec<String>>,
) -> (Option<SalveAdmission>, bool, bool) {
    let salve_old_key = course::salve_path_read(salve_entry);
    let salve_state = salve_source_apply(salve_entry, salve_admission, salve_guard, salve_paths);
    let salve_retirement = !matches!(
        &salve_state,
        SalveAdmissionState::SalveAdmissionContinuation
    );
    let salve_stop_flag = salve_retirement
        && salve_old_key
            .as_deref()
            .is_some_and(|salve_key| course::salve_source_clear(salve_entry, salve_key));
    let salve_opening =
        if let SalveAdmissionState::SalveAdmissionOpening(salve_admission) = salve_state {
            course::salve_result_clear(salve_entry, &salve_admission.salve_admission_path);
            Some(salve_admission)
        } else {
            None
        };
    (salve_opening, salve_stop_flag, salve_retirement)
}

pub(super) struct SalveOpeningWork {
    pub(super) salve_opening_id: u64,
    pub(super) salve_opening_path: String,
    pub(super) salve_opening_milliseconds: u64,
    pub(super) salve_opening_retention: SalvePlan,
}

pub(super) enum SalveOpeningFault {
    SalveSealFault(String),
    SalvePlanFault(String),
}

pub(super) struct SalveOrderTicket {
    pub(super) salve_ticket_serial: u64,
    pub(super) salve_ticket_entry: SalvePendingEntry,
}

pub(super) fn salve_opening_prepare(
    salve_entry: &SalveTab,
    salve_admission: SalveAdmission,
) -> SalveOpeningWork {
    SalveOpeningWork {
        salve_opening_id: salve_admission.salve_admission_opening,
        salve_opening_path: salve_admission.salve_admission_path,
        salve_opening_milliseconds: course::salve_milliseconds_read(
            salve_admission.salve_admission_duration,
        ),
        salve_opening_retention: salve_entry.salve_tab_retention.clone(),
    }
}

pub(super) fn salve_opening_apply(
    salve_entry: &mut SalveTab,
    salve_work: &SalveOpeningWork,
    salve_reply: Result<(SalveSeal, SalvePlan), SalveOpeningFault>,
) -> Option<plan::SalveTrace> {
    let salve_opening_id = salve_work.salve_opening_id;
    let (salve_seal, salve_plan, salve_trace) = match salve_reply {
        Ok((salve_seal, salve_plan)) => (Some(salve_seal), salve_plan, None),
        Err(salve_fault) => {
            let salve_plan = retention::salve_plan_resolve(
                &SalvePlan::default(),
                &salve_work.salve_opening_retention,
            );
            let (salve_summary, salve_detail) = match salve_fault {
                SalveOpeningFault::SalvePlanFault(salve_detail) => (
                    "Source plan restore failed; carried settings kept.",
                    salve_detail,
                ),
                SalveOpeningFault::SalveSealFault(salve_detail) => (
                    "Source seal read failed; carried settings kept.",
                    salve_detail,
                ),
            };
            session::salve_binding_clear(salve_entry);
            salve_entry.salve_tab_restriction = true;
            (
                None,
                salve_plan,
                Some(plan::salve_caution_format(salve_summary, salve_detail)),
            )
        }
    };
    if let Some(salve_seal) = salve_seal {
        session::salve_binding_set(salve_entry, salve_opening_id, salve_seal, salve_plan);
    } else {
        salve_entry.salve_tab_intent = salve_plan;
    }
    salve_trace
}

pub(super) fn salve_order_prepare(salve_entry: &mut SalveTab) -> Option<SalveOrderTicket> {
    if salve_entry.salve_tab_work.is_some() {
        return None;
    }
    let salve_item = salve_entry.salve_tab_orders.pop_front()?;
    salve_entry.salve_tab_serial = salve_entry.salve_tab_serial.saturating_add(1);
    Some(SalveOrderTicket {
        salve_ticket_serial: salve_entry.salve_tab_serial,
        salve_ticket_entry: salve_item,
    })
}

pub(super) fn salve_order_apply(
    salve_entry: &mut SalveTab,
    salve_ticket_serial: u64,
    salve_ticket_path: String,
    salve_reply: Result<(Arc<AtomicBool>, MarshalToken), String>,
) -> Option<plan::SalveTrace> {
    match salve_reply {
        Ok((salve_cancellation, salve_token)) => {
            salve_entry.salve_tab_work = Some(SalveActiveWork {
                salve_active_token: salve_token,
                salve_active_serial: salve_ticket_serial,
                salve_active_path: salve_ticket_path,
                salve_active_cancellation: salve_cancellation,
            });
            None
        }
        Err(salve_detail) => {
            salve_entry
                .salve_tab_fractions
                .remove(&course::salve_key_read(&salve_ticket_path));
            course::salve_result_set(
                salve_entry,
                &salve_ticket_path,
                SalveOutcome::SalveFailureState(salve_detail.clone()),
            );
            Some(plan::salve_caution_format(
                "Source diagnosis dispatch failed.",
                salve_detail,
            ))
        }
    }
}
