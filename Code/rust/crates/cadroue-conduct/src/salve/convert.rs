use alloc::vec::Vec;

use cadroue_workbench::salve::contract::{
    SalveBasis, SalveEditOrder, SalveEditReply, SalveForm, SalveKind, SalveNotice, SalveReading,
    SalveRefusal, SalveResult,
};

use crate::salve::contract::{SalveReadSink, SalveReadView};

pub(super) fn salve_edit_read<'input>(
    salve_edit_kind: u8,
    salve_kind_name: &'input str,
    salve_value: u8,
) -> SalveEditOrder<'input> {
    match salve_edit_kind {
        0 => SalveEditOrder::SalveChangeOrder(salve_kind_name, salve_value != 0),
        1 => SalveEditOrder::SalvePersistOrder(salve_kind_name, salve_value != 0),
        2 => SalveEditOrder::SalveEnableOrder(salve_value != 0),
        3 => SalveEditOrder::SalveRetainOrder(salve_value != 0),
        4 => SalveEditOrder::SalveFormatOrder(if salve_value == 0 {
            SalveForm::SalveFormReunion
        } else {
            SalveForm::SalveFormSeparation
        }),
        _ => SalveEditOrder::SalveSetOrder(if salve_value == 0 {
            SalveBasis::SalveBasisSource
        } else {
            SalveBasis::SalveRepairedBasis
        }),
    }
}

pub(super) fn salve_refusal_convert(salve_refusal: &SalveRefusal) -> (u8, Option<&str>) {
    match salve_refusal {
        SalveRefusal::SalveRefusalAbsence => (2, None),
        SalveRefusal::SalveRefusalUnsuitability => (3, None),
        SalveRefusal::SalveUnknownRefusal => (5, None),
        SalveRefusal::SalveUnloadedRefusal => (6, None),
        SalveRefusal::SalveRefusalBlockage => (7, None),
        SalveRefusal::SalveRefusalOpening => (9, None),
        SalveRefusal::SalveRefusalFailure(salve_detail) => (10, Some(salve_detail.as_str())),
    }
}

pub(super) fn salve_run_convert(
    salve_result: &Result<Option<SalveNotice>, SalveRefusal>,
) -> (u8, Option<&str>) {
    match salve_result {
        Ok(Some(_)) => (1, None),
        Ok(None) => (8, None),
        Err(salve_refusal) => salve_refusal_convert(salve_refusal),
    }
}

const fn salve_kind_convert(salve_kind: SalveKind) -> u8 {
    match salve_kind {
        SalveKind::SalveKindContainer => 1,
        SalveKind::SalveKindTruncation => 2,
        SalveKind::SalveKindTransport => 3,
        SalveKind::SalveKindMetadata => 4,
        SalveKind::SalveKindIndex => 5,
        SalveKind::SalveKindFraming => 6,
        SalveKind::SalveKindConfiguration => 7,
        SalveKind::SalveKindTiming => 8,
        SalveKind::SalveSecondaryKind => 9,
        SalveKind::SalveSliceKind => 10,
        SalveKind::SalveCodedKind => 11,
    }
}

pub(super) fn salve_edit_convert(
    salve_result: &Result<SalveEditReply, SalveRefusal>,
) -> (u8, Option<&str>) {
    match salve_result {
        Ok(_) => (1, None),
        Err(salve_refusal) => salve_refusal_convert(salve_refusal),
    }
}

fn salve_result_convert(salve_result: &SalveResult) -> (u8, u8, u8, f64, &str) {
    match salve_result {
        SalveResult::SalveUncheckedResult => (0, 0, 0, 0.0, ""),
        SalveResult::SalveScanningResult(salve_fraction) => (1, 0, 0, *salve_fraction, ""),
        SalveResult::SalveCleanResult => (2, 0, 0, 0.0, ""),
        SalveResult::SalveDefectResult {
            salve_defect_kind,
            salve_defect_evidence,
            salve_defect_prefix,
        } => (
            3,
            salve_kind_convert(*salve_defect_kind),
            u8::from(*salve_defect_prefix),
            0.0,
            salve_defect_evidence.as_str(),
        ),
        SalveResult::SalveFailureResult(salve_detail) => (4, 0, 0, 0.0, salve_detail.as_str()),
    }
}

const fn salve_empty_build() -> SalveReadView {
    SalveReadView {
        salve_reply_kind: 0,
        salve_standing: 1,
        salve_stage_repair: 0,
        salve_stage_persistence: 0,
        salve_stage_presence: 0,
        salve_salvage_activation: 0,
        salve_salvage_persistence: 0,
        salve_salvage_form: 0,
        salve_salvage_basis: 0,
        salve_salvage_availability: 0,
        salve_guard: 0,
        salve_scanning: 0,
        salve_result_kind: 0,
        salve_defect_kind: 0,
        salve_defect_prefix: 0,
        salve_fraction: 0.0,
        salve_defects: [].as_ptr(),
        salve_defect_count: 0,
        salve_detail_bytes: "".as_ptr(),
        salve_detail_length: 0,
    }
}

pub(super) unsafe fn salve_read_send(
    salve_result: &Result<SalveReading, SalveRefusal>,
    conduct_context: isize,
    salve_sink: SalveReadSink,
) {
    let salve_defects: Vec<u8>;
    let salve_view = match salve_result {
        Ok(SalveReading::SalveStageReading(salve_stage)) => {
            salve_defects = salve_stage
                .salve_stage_defects
                .iter()
                .copied()
                .map(salve_kind_convert)
                .collect();
            let (
                salve_result_kind,
                salve_defect_kind,
                salve_defect_prefix,
                salve_fraction,
                salve_detail,
            ) = salve_result_convert(&salve_stage.salve_stage_result);
            SalveReadView {
                salve_stage_repair: u8::from(salve_stage.salve_stage_repair),
                salve_stage_persistence: u8::from(salve_stage.salve_stage_persistence),
                salve_stage_presence: u8::from(salve_stage.salve_stage_presence),
                salve_guard: u8::from(salve_stage.salve_stage_guard),
                salve_scanning: u8::from(salve_stage.salve_stage_scanning),
                salve_result_kind,
                salve_defect_kind,
                salve_defect_prefix,
                salve_fraction,
                salve_defects: salve_defects.as_ptr(),
                salve_defect_count: salve_defects.len(),
                salve_detail_bytes: salve_detail.as_ptr(),
                salve_detail_length: salve_detail.len(),
                ..salve_empty_build()
            }
        }
        Ok(SalveReading::SalveSalvageReading(salve_salvage)) => {
            salve_defects = salve_salvage
                .salve_salvage_defects
                .iter()
                .copied()
                .map(salve_kind_convert)
                .collect();
            SalveReadView {
                salve_reply_kind: 1,
                salve_salvage_activation: u8::from(salve_salvage.salve_salvage_activation),
                salve_salvage_persistence: u8::from(salve_salvage.salve_salvage_persistence),
                salve_salvage_form: u8::from(matches!(
                    salve_salvage.salve_salvage_form,
                    SalveForm::SalveFormSeparation
                )),
                salve_salvage_basis: u8::from(matches!(
                    salve_salvage.salve_salvage_basis,
                    SalveBasis::SalveRepairedBasis
                )),
                salve_salvage_availability: u8::from(salve_salvage.salve_salvage_availability),
                salve_guard: u8::from(salve_salvage.salve_salvage_guard),
                salve_scanning: u8::from(salve_salvage.salve_salvage_scanning),
                salve_fraction: salve_salvage.salve_salvage_fraction,
                salve_defects: salve_defects.as_ptr(),
                salve_defect_count: salve_defects.len(),
                ..salve_empty_build()
            }
        }
        Err(salve_refusal) => {
            let (salve_standing, salve_detail) = salve_refusal_convert(salve_refusal);
            let salve_detail = salve_detail.unwrap_or("");
            SalveReadView {
                salve_reply_kind: 2,
                salve_standing,
                salve_detail_bytes: salve_detail.as_ptr(),
                salve_detail_length: salve_detail.len(),
                ..salve_empty_build()
            }
        }
    };
    unsafe { salve_sink(conduct_context, &salve_view) };
}
