use alloc::{format, string::String};

use super::contract::{
    SalveBasis, SalveForm, SalveKind, SalvePlan, SalvePlanSalvage, SalveRefusal,
};
use super::course;
use super::retention;
use super::session::{self, SalveSeal, SalveTab};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum SalveEdit {
    SalveEditRepair(SalveKind, bool),
    SalveEditPersistence(SalveKind, bool),
    SalveEditActivation(bool),
    SalveEditRetention(bool),
    SalveEditForm(SalveForm),
    SalveEditBasis(SalveBasis),
}

pub(super) struct SalveTrace {
    pub(super) salve_trace_severity: u8,
    pub(super) salve_trace_summary: String,
    pub(super) salve_trace_detail: Option<String>,
}

fn salve_edit_start(
    salve_entry: &SalveTab,
) -> Result<Option<(SalvePlan, SalveSeal)>, SalveRefusal> {
    let Some((_, salve_edit_intent)) = course::salve_presence_read(salve_entry) else {
        return Ok(None);
    };
    if course::salve_blockage_check(salve_entry) {
        return Err(SalveRefusal::SalveRefusalBlockage);
    }
    let Some(salve_edit_binding) = session::salve_binding_read(salve_entry) else {
        return Err(SalveRefusal::SalveRefusalFailure(String::from(
            "The source has no Fix write authority.",
        )));
    };
    if salve_entry.salve_tab_admission != Some(salve_edit_binding.salve_binding_opening) {
        return Err(SalveRefusal::SalveRefusalBlockage);
    }
    if salve_entry.salve_tab_authority != Some(false) {
        return Err(SalveRefusal::SalveRefusalFailure(String::from(
            "The source has no Fix write authority.",
        )));
    }
    Ok(Some((
        salve_edit_intent.clone(),
        salve_edit_binding.salve_binding_seal.clone(),
    )))
}

pub(super) fn salve_edit_prepare(
    salve_entry: &mut SalveTab,
    salve_edit: &SalveEdit,
) -> Result<Option<(SalvePlan, SalveSeal)>, SalveRefusal> {
    if matches!(
        salve_edit,
        SalveEdit::SalveEditBasis(SalveBasis::SalveRepairedBasis)
    ) && !salve_entry
        .salve_tab_intent
        .salve_plan_entries
        .iter()
        .any(|salve_item| salve_item.salve_plan_repair)
    {
        return Err(SalveRefusal::SalveRefusalBlockage);
    }
    let Some((mut salve_edit_plan, salve_edit_seal)) = salve_edit_start(salve_entry)? else {
        if salve_entry.salve_tab_guard {
            return Err(SalveRefusal::SalveRefusalBlockage);
        }
        let mut salve_edit_plan = core::mem::take(&mut salve_entry.salve_tab_intent);
        salve_edit_apply(&mut salve_edit_plan, None, salve_edit);
        salve_edit_accept(salve_entry, salve_edit_plan, salve_edit);
        return Ok(None);
    };
    salve_edit_apply(&mut salve_edit_plan, None, salve_edit);
    Ok(Some((salve_edit_plan, salve_edit_seal)))
}

pub(super) fn salve_edit_accept(
    salve_entry: &mut SalveTab,
    salve_edit_plan: SalvePlan,
    salve_edit: &SalveEdit,
) {
    salve_edit_apply(
        &mut salve_entry.salve_tab_retention,
        Some(&salve_edit_plan),
        salve_edit,
    );
    salve_entry
        .salve_tab_retention
        .salve_plan_entries
        .retain(|salve_item| salve_item.salve_plan_persistence);
    if !salve_entry
        .salve_tab_retention
        .salve_plan_salvage
        .salve_plan_persistence
    {
        salve_entry.salve_tab_retention.salve_plan_salvage = SalvePlanSalvage::default();
    }
    salve_entry.salve_tab_intent = salve_edit_plan;
}

fn salve_edit_apply(
    salve_plan: &mut SalvePlan,
    salve_source: Option<&SalvePlan>,
    salve_edit: &SalveEdit,
) {
    match *salve_edit {
        SalveEdit::SalveEditRepair(salve_kind, salve_value) => {
            retention::salve_operation_update(
                salve_plan,
                salve_kind,
                Some(salve_value),
                None,
                true,
            );
            retention::salve_basis_normalize(salve_plan);
        }
        SalveEdit::SalveEditPersistence(salve_kind, salve_value) => match salve_source {
            Some(salve_source) => {
                let salve_repair = salve_source
                    .salve_plan_entries
                    .iter()
                    .find(|salve_entry| salve_entry.salve_plan_kind == salve_kind)
                    .is_some_and(|salve_entry| salve_entry.salve_plan_repair);
                retention::salve_operation_update(
                    salve_plan,
                    salve_kind,
                    Some(salve_repair),
                    Some(salve_value),
                    salve_value,
                );
            }
            None => retention::salve_operation_update(
                salve_plan,
                salve_kind,
                None,
                Some(salve_value),
                true,
            ),
        },
        SalveEdit::SalveEditActivation(salve_value) => {
            salve_plan.salve_plan_salvage.salve_plan_activity = salve_value;
        }
        SalveEdit::SalveEditRetention(salve_value) => {
            if let Some(salve_source) = salve_source
                && salve_value
                && !salve_plan.salve_plan_salvage.salve_plan_persistence
            {
                salve_plan.salve_plan_salvage = salve_source.salve_plan_salvage;
            } else {
                salve_plan.salve_plan_salvage.salve_plan_persistence = salve_value;
            }
        }
        SalveEdit::SalveEditForm(salve_mode) => {
            salve_plan.salve_plan_salvage.salve_plan_form = salve_mode;
        }
        SalveEdit::SalveEditBasis(salve_basis) => match salve_source {
            Some(salve_source) => {
                salve_plan.salve_plan_salvage.salve_plan_basis =
                    salve_source.salve_plan_salvage.salve_plan_basis;
            }
            None => {
                salve_plan.salve_plan_salvage.salve_plan_basis = salve_basis;
                retention::salve_basis_normalize(salve_plan);
            }
        },
    }
}

pub(super) fn salve_success_format(
    salve_name: &str,
    salve_count: usize,
    salve_storage_flag: bool,
) -> SalveTrace {
    let salve_detail = if salve_storage_flag {
        format!("{salve_name} ({salve_count} findings from cache)")
    } else {
        format!("{salve_name} ({salve_count} findings)")
    };
    SalveTrace {
        salve_trace_severity: 1,
        salve_trace_summary: String::from("Source diagnosis finished."),
        salve_trace_detail: Some(salve_detail),
    }
}

pub(super) fn salve_failure_format(salve_name: &str, salve_detail: String) -> SalveTrace {
    SalveTrace {
        salve_trace_severity: 2,
        salve_trace_summary: String::from("Source diagnosis failed."),
        salve_trace_detail: Some(format!("{salve_name}: {salve_detail}")),
    }
}

pub(super) fn salve_caution_format(salve_summary: &str, salve_detail: String) -> SalveTrace {
    SalveTrace {
        salve_trace_severity: 2,
        salve_trace_summary: String::from(salve_summary),
        salve_trace_detail: Some(salve_detail),
    }
}
