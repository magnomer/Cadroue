use alloc::vec::Vec;

use crate::quire::contract::QuireKind;

use super::contract::{
    SalveEditOrder, SalveKind, SalvePlan, SalveReading, SalveRefusal, SalveResult,
    SalveSalvageView, SalveStage, SalveTarget,
};
use super::course::SalveView;
use super::plan::SalveEdit;
use super::session::SalveOutcome;

pub(super) fn salve_kind_parse(salve_input: &str) -> Option<SalveKind> {
    match salve_input.trim().to_ascii_lowercase().as_str() {
        "container" => Some(SalveKind::SalveKindContainer),
        "truncation" => Some(SalveKind::SalveKindTruncation),
        "transport" => Some(SalveKind::SalveKindTransport),
        "metadata" => Some(SalveKind::SalveKindMetadata),
        "index" => Some(SalveKind::SalveKindIndex),
        "framing" => Some(SalveKind::SalveKindFraming),
        "config" | "configuration" => Some(SalveKind::SalveKindConfiguration),
        "timing" => Some(SalveKind::SalveKindTiming),
        "secondary" => Some(SalveKind::SalveSecondaryKind),
        "coded" => Some(SalveKind::SalveCodedKind),
        "ffvone" => Some(SalveKind::SalveSliceKind),
        _ => None,
    }
}

fn salve_target_parse(salve_input: &str) -> Option<SalveTarget> {
    if salve_input.trim().eq_ignore_ascii_case("salvage") {
        return Some(SalveTarget::SalveTargetSalvage);
    }
    salve_kind_parse(salve_input).map(SalveTarget::SalveTargetKind)
}

fn salve_operation_read(salve_plan: &SalvePlan, salve_kind: SalveKind) -> (bool, bool) {
    salve_plan
        .salve_plan_entries
        .iter()
        .find(|salve_item| salve_item.salve_plan_kind == salve_kind)
        .map_or((false, false), |salve_item| {
            (
                salve_item.salve_plan_repair,
                salve_item.salve_plan_persistence,
            )
        })
}

fn salve_availability_read(salve_view: &SalveView) -> bool {
    salve_view
        .salve_view_intent
        .salve_plan_entries
        .iter()
        .any(|salve_item| salve_item.salve_plan_repair)
}

fn salve_defects_read(salve_view: &SalveView) -> Vec<SalveKind> {
    let SalveOutcome::SalveDefectState(salve_items) = &salve_view.salve_view_result else {
        return Vec::new();
    };
    let mut salve_list: Vec<SalveKind> = Vec::new();
    for salve_item in salve_items {
        if !salve_list.contains(&salve_item.salve_finding_kind) {
            salve_list.push(salve_item.salve_finding_kind);
        }
    }
    salve_list
}

fn salve_result_build(salve_view: &SalveView, salve_kind: SalveKind) -> SalveResult {
    match &salve_view.salve_view_result {
        SalveOutcome::SalveUncheckedState => SalveResult::SalveUncheckedResult,
        SalveOutcome::SalveScanningState => {
            SalveResult::SalveScanningResult(salve_view.salve_view_fraction)
        }
        SalveOutcome::SalveCleanState => SalveResult::SalveCleanResult,
        SalveOutcome::SalveFailureState(salve_detail) => {
            SalveResult::SalveFailureResult(salve_detail.clone())
        }
        SalveOutcome::SalveDefectState(salve_items) => {
            if let Some(salve_item) = salve_items
                .iter()
                .find(|salve_entry| salve_entry.salve_finding_kind == salve_kind)
            {
                SalveResult::SalveDefectResult {
                    salve_defect_kind: salve_item.salve_finding_kind,
                    salve_defect_evidence: salve_item.salve_finding_evidence.clone(),
                    salve_defect_prefix: salve_item.salve_finding_prefix,
                }
            } else {
                SalveResult::SalveCleanResult
            }
        }
    }
}

fn salve_stage_build(salve_view: &SalveView, salve_kind: SalveKind) -> SalveStage {
    let (salve_stage_repair, salve_stage_persistence) =
        salve_operation_read(&salve_view.salve_view_intent, salve_kind);
    SalveStage {
        salve_stage_kind: salve_kind,
        salve_stage_repair,
        salve_stage_persistence,
        salve_stage_scanning: salve_view.salve_view_scanning,
        salve_stage_guard: salve_view.salve_view_guard,
        salve_stage_presence: salve_view.salve_view_presence,
        salve_stage_defects: salve_defects_read(salve_view),
        salve_stage_result: salve_result_build(salve_view, salve_kind),
    }
}

fn salve_salvage_build(salve_view: &SalveView) -> SalveSalvageView {
    let salve_salvage = salve_view.salve_view_intent.salve_plan_salvage;
    SalveSalvageView {
        salve_salvage_activation: salve_salvage.salve_plan_activity,
        salve_salvage_persistence: salve_salvage.salve_plan_persistence,
        salve_salvage_form: salve_salvage.salve_plan_form,
        salve_salvage_basis: salve_salvage.salve_plan_basis,
        salve_salvage_guard: salve_view.salve_view_guard,
        salve_salvage_availability: salve_availability_read(salve_view),
        salve_salvage_scanning: salve_view.salve_view_scanning,
        salve_salvage_fraction: salve_view.salve_view_fraction,
        salve_salvage_defects: salve_defects_read(salve_view),
    }
}

pub(super) fn salve_reading_build(
    salve_view: &SalveView,
    salve_stage: &str,
) -> Result<SalveReading, SalveRefusal> {
    let salve_target = salve_target_parse(salve_stage).ok_or(SalveRefusal::SalveUnknownRefusal)?;
    Ok(match salve_target {
        SalveTarget::SalveTargetSalvage => {
            SalveReading::SalveSalvageReading(salve_salvage_build(salve_view))
        }
        SalveTarget::SalveTargetKind(salve_kind) => {
            SalveReading::SalveStageReading(salve_stage_build(salve_view, salve_kind))
        }
    })
}

pub(super) fn salve_edit_resolve(
    salve_edit_order: SalveEditOrder<'_>,
) -> Result<(Option<SalveTarget>, SalveEdit), SalveRefusal> {
    match salve_edit_order {
        SalveEditOrder::SalveChangeOrder(salve_kind, salve_value) => {
            let salve_target =
                salve_kind_parse(salve_kind).ok_or(SalveRefusal::SalveUnknownRefusal)?;
            Ok((
                Some(SalveTarget::SalveTargetKind(salve_target)),
                SalveEdit::SalveEditRepair(salve_target, salve_value),
            ))
        }
        SalveEditOrder::SalvePersistOrder(salve_kind, salve_value) => {
            let salve_target =
                salve_kind_parse(salve_kind).ok_or(SalveRefusal::SalveUnknownRefusal)?;
            Ok((
                None,
                SalveEdit::SalveEditPersistence(salve_target, salve_value),
            ))
        }
        SalveEditOrder::SalveEnableOrder(salve_value) => Ok((
            Some(SalveTarget::SalveTargetSalvage),
            SalveEdit::SalveEditActivation(salve_value),
        )),
        SalveEditOrder::SalveRetainOrder(salve_value) => {
            Ok((None, SalveEdit::SalveEditRetention(salve_value)))
        }
        SalveEditOrder::SalveFormatOrder(salve_form) => {
            Ok((None, SalveEdit::SalveEditForm(salve_form)))
        }
        SalveEditOrder::SalveSetOrder(salve_basis) => {
            Ok((None, SalveEdit::SalveEditBasis(salve_basis)))
        }
    }
}

pub(super) fn salve_guard_check(
    salve_tab_kind: Option<QuireKind>,
    salve_opening: Option<u64>,
    salve_rack_opening: Option<u64>,
) -> Result<(), SalveRefusal> {
    match salve_tab_kind {
        None => return Err(SalveRefusal::SalveRefusalAbsence),
        Some(QuireKind::QuireKindFix) => {}
        Some(_) => return Err(SalveRefusal::SalveRefusalUnsuitability),
    }
    if salve_opening.is_some() && salve_rack_opening != salve_opening {
        return Err(SalveRefusal::SalveRefusalOpening);
    }
    Ok(())
}
