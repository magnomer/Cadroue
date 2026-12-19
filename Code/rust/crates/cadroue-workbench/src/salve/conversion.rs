use alloc::{string::String, sync::Arc, vec::Vec};
use cadroue_application::marshal::contract::MarshalAnswer;

use cadroue_application::cache::contract::{
    CacheDefectKind, CacheFailure, CachePlan, CachePlanEntry, CachePlanSalvage, CacheSalvageBasis,
    CacheSalvageForm, CacheStamp,
};
use cadroue_application::mender::contract::{
    MenderFinding, MenderKind, MenderScanAnswer, MenderScanOrder, MenderScanRefusal, MenderScanWake,
};
use cadroue_application::spoor::contract::SpoorSeverity;

use super::contract::{
    SalveBasis, SalveFinding, SalveForm, SalveKind, SalvePlan, SalvePlanEntry, SalvePlanSalvage,
    SalveReport, SalveScanRefusal, SalveWakePort,
};
use super::session::{SalvePendingEntry, SalveSeal};
use super::work::SalveOpeningFault;

pub(super) fn salve_order_build(
    salve_encoder: String,
    salve_probe: String,
    salve_order: &SalvePendingEntry,
) -> MenderScanOrder {
    MenderScanOrder {
        mender_scan_encoder: salve_encoder,
        mender_scan_probe: salve_probe,
        mender_scan_path: salve_order.salve_entry_path.clone(),
        mender_scan_force: salve_order.salve_entry_force,
        mender_scan_kinds: Vec::new(),
        mender_scan_duration: salve_order.salve_entry_duration,
    }
}

pub(super) fn salve_leaf_select(salve_leaf: &str, salve_path: &str) -> String {
    if salve_leaf.is_empty() {
        String::from(salve_path)
    } else {
        String::from(salve_leaf)
    }
}

pub(super) fn salve_fraction_build(salve_path: String, salve_fraction: f64) -> SalveReport {
    SalveReport::SalveFractionNotice {
        salve_notice_path: salve_path,
        salve_notice_fraction: salve_fraction,
    }
}

pub(super) fn salve_plan_parse(
    salve_reply: Result<Option<CachePlan>, CacheFailure>,
) -> Result<SalvePlan, SalveOpeningFault> {
    Ok(salve_reply
        .map_err(|salve_failure| {
            SalveOpeningFault::SalvePlanFault(salve_failure_format(salve_failure))
        })?
        .map(salve_plan_convert)
        .unwrap_or_default())
}

pub(super) fn salve_stamp_convert(salve_stamp: CacheStamp) -> SalveSeal {
    SalveSeal {
        salve_seal_path: salve_stamp.cache_stamp_path,
        salve_seal_size: salve_stamp.cache_stamp_size,
        salve_seal_stamp: salve_stamp.cache_stamp_time,
        salve_seal_duration: salve_stamp.cache_stamp_duration,
    }
}

pub(super) fn salve_stamp_build(salve_seal: &SalveSeal) -> CacheStamp {
    CacheStamp {
        cache_stamp_path: salve_seal.salve_seal_path.clone(),
        cache_stamp_size: salve_seal.salve_seal_size,
        cache_stamp_time: salve_seal.salve_seal_stamp,
        cache_stamp_duration: salve_seal.salve_seal_duration,
    }
}

fn salve_plan_convert(salve_plan: CachePlan) -> SalvePlan {
    SalvePlan {
        salve_plan_entries: salve_plan
            .cache_plan_entry
            .into_iter()
            .map(|salve_entry| SalvePlanEntry {
                salve_plan_kind: salve_defect_convert(salve_entry.cache_plan_kind),
                salve_plan_repair: salve_entry.cache_plan_repair,
                salve_plan_persistence: salve_entry.cache_plan_persistence,
            })
            .collect(),
        salve_plan_salvage: SalvePlanSalvage {
            salve_plan_activity: salve_plan.cache_plan_salvage.cache_plan_activity,
            salve_plan_persistence: salve_plan.cache_plan_salvage.cache_plan_persistence,
            salve_plan_form: match salve_plan.cache_plan_salvage.cache_plan_form {
                CacheSalvageForm::CacheSalvageReunion => SalveForm::SalveFormReunion,
                CacheSalvageForm::CacheSalvageSeparation => SalveForm::SalveFormSeparation,
            },
            salve_plan_basis: match salve_plan.cache_plan_salvage.cache_plan_basis {
                CacheSalvageBasis::CacheSalvageSource => SalveBasis::SalveBasisSource,
                CacheSalvageBasis::CacheRepairedBasis => SalveBasis::SalveRepairedBasis,
            },
        },
    }
}

pub(super) fn salve_plan_build(salve_plan: &SalvePlan) -> CachePlan {
    CachePlan {
        cache_plan_entry: salve_plan
            .salve_plan_entries
            .iter()
            .map(|salve_entry| CachePlanEntry {
                cache_plan_kind: salve_defect_build(salve_entry.salve_plan_kind),
                cache_plan_repair: salve_entry.salve_plan_repair,
                cache_plan_persistence: salve_entry.salve_plan_persistence,
            })
            .collect(),
        cache_plan_salvage: CachePlanSalvage {
            cache_plan_activity: salve_plan.salve_plan_salvage.salve_plan_activity,
            cache_plan_persistence: salve_plan.salve_plan_salvage.salve_plan_persistence,
            cache_plan_form: match salve_plan.salve_plan_salvage.salve_plan_form {
                SalveForm::SalveFormReunion => CacheSalvageForm::CacheSalvageReunion,
                SalveForm::SalveFormSeparation => CacheSalvageForm::CacheSalvageSeparation,
            },
            cache_plan_basis: match salve_plan.salve_plan_salvage.salve_plan_basis {
                SalveBasis::SalveBasisSource => CacheSalvageBasis::CacheSalvageSource,
                SalveBasis::SalveRepairedBasis => CacheSalvageBasis::CacheRepairedBasis,
            },
        },
    }
}

pub(super) fn salve_findings_convert(salve_findings: Vec<MenderFinding>) -> Vec<SalveFinding> {
    salve_findings
        .into_iter()
        .map(|salve_finding| SalveFinding {
            salve_finding_kind: salve_kind_convert(salve_finding.mender_finding_kind),
            salve_finding_evidence: salve_finding.mender_finding_evidence,
            salve_finding_prefix: salve_finding.mender_finding_prefix,
        })
        .collect()
}

pub(super) fn salve_failure_format(salve_failure: CacheFailure) -> String {
    match salve_failure {
        CacheFailure::CachePathFailure(salve_detail)
        | CacheFailure::CacheStorageFailure(salve_detail) => salve_detail,
        CacheFailure::CacheInvalidFailure => String::from("Fix cache plan is invalid."),
        CacheFailure::CacheCorruptFailure => String::from("Fix cache plan is corrupt."),
    }
}

pub(super) fn salve_severity_convert(salve_severity: u8) -> SpoorSeverity {
    match salve_severity {
        0 | 1 => SpoorSeverity::SpoorSeverityInfo,
        2 => SpoorSeverity::SpoorSeverityCaution,
        _ => SpoorSeverity::SpoorSeverityFault,
    }
}

pub(super) fn salve_wake_build(
    salve_wake: SalveWakePort,
    salve_tab: [u8; 16],
    salve_serial: u64,
    salve_path: String,
) -> MenderScanWake {
    Arc::new(move |_, salve_answer| {
        let salve_result = match salve_answer {
            MarshalAnswer::MarshalAnswerValue(salve_result) => salve_result,
            MarshalAnswer::MarshalAnswerCancellation => {
                Err(MenderScanRefusal::MenderScanCancellation)
            }
            MarshalAnswer::MarshalAnswerPanic => Err(MenderScanRefusal::MenderScanFailure(
                String::from("Source diagnosis worker failed."),
            )),
        };
        salve_wake(
            salve_tab,
            salve_serial,
            salve_notice_build(salve_path.clone(), salve_result),
        );
    })
}

fn salve_notice_build(
    salve_path: String,
    salve_result: Result<MenderScanAnswer, MenderScanRefusal>,
) -> SalveReport {
    match salve_result {
        Ok(salve_answer) if salve_answer.mender_scan_storage => SalveReport::SalveStoredNotice {
            salve_notice_path: salve_path,
            salve_notice_items: salve_findings_convert(salve_answer.mender_scan_findings),
        },
        Ok(salve_answer) => SalveReport::SalveScanNotice {
            salve_notice_path: salve_path,
            salve_notice_reply: Ok(salve_findings_convert(salve_answer.mender_scan_findings)),
            salve_save_failure: salve_answer.mender_save_failure,
        },
        Err(MenderScanRefusal::MenderScanCancellation) => SalveReport::SalveScanNotice {
            salve_notice_path: salve_path,
            salve_notice_reply: Err(SalveScanRefusal::SalveScanCancellation),
            salve_save_failure: None,
        },
        Err(MenderScanRefusal::MenderScanFailure(salve_detail)) => SalveReport::SalveScanNotice {
            salve_notice_path: salve_path,
            salve_notice_reply: Err(SalveScanRefusal::SalveScanFailure(salve_detail)),
            salve_save_failure: None,
        },
    }
}

fn salve_defect_convert(salve_kind: CacheDefectKind) -> SalveKind {
    match salve_kind {
        CacheDefectKind::CacheDefectContainer => SalveKind::SalveKindContainer,
        CacheDefectKind::CacheDefectTruncation => SalveKind::SalveKindTruncation,
        CacheDefectKind::CacheDefectTransport => SalveKind::SalveKindTransport,
        CacheDefectKind::CacheDefectMetadata => SalveKind::SalveKindMetadata,
        CacheDefectKind::CacheDefectIndex => SalveKind::SalveKindIndex,
        CacheDefectKind::CacheDefectFraming => SalveKind::SalveKindFraming,
        CacheDefectKind::CacheDefectConfiguration => SalveKind::SalveKindConfiguration,
        CacheDefectKind::CacheDefectTiming => SalveKind::SalveKindTiming,
        CacheDefectKind::CacheSecondaryDefect => SalveKind::SalveSecondaryKind,
        CacheDefectKind::CacheSliceDefect => SalveKind::SalveSliceKind,
        CacheDefectKind::CacheCodedDefect => SalveKind::SalveCodedKind,
    }
}

fn salve_defect_build(salve_kind: SalveKind) -> CacheDefectKind {
    match salve_kind {
        SalveKind::SalveKindContainer => CacheDefectKind::CacheDefectContainer,
        SalveKind::SalveKindTruncation => CacheDefectKind::CacheDefectTruncation,
        SalveKind::SalveKindTransport => CacheDefectKind::CacheDefectTransport,
        SalveKind::SalveKindMetadata => CacheDefectKind::CacheDefectMetadata,
        SalveKind::SalveKindIndex => CacheDefectKind::CacheDefectIndex,
        SalveKind::SalveKindFraming => CacheDefectKind::CacheDefectFraming,
        SalveKind::SalveKindConfiguration => CacheDefectKind::CacheDefectConfiguration,
        SalveKind::SalveKindTiming => CacheDefectKind::CacheDefectTiming,
        SalveKind::SalveSecondaryKind => CacheDefectKind::CacheSecondaryDefect,
        SalveKind::SalveSliceKind => CacheDefectKind::CacheSliceDefect,
        SalveKind::SalveCodedKind => CacheDefectKind::CacheCodedDefect,
    }
}

fn salve_kind_convert(salve_kind: MenderKind) -> SalveKind {
    match salve_kind {
        MenderKind::MenderKindContainer => SalveKind::SalveKindContainer,
        MenderKind::MenderKindTruncation => SalveKind::SalveKindTruncation,
        MenderKind::MenderKindTransport => SalveKind::SalveKindTransport,
        MenderKind::MenderKindMetadata => SalveKind::SalveKindMetadata,
        MenderKind::MenderKindIndex => SalveKind::SalveKindIndex,
        MenderKind::MenderKindFraming => SalveKind::SalveKindFraming,
        MenderKind::MenderKindConfiguration => SalveKind::SalveKindConfiguration,
        MenderKind::MenderKindTiming => SalveKind::SalveKindTiming,
        MenderKind::MenderSecondaryKind => SalveKind::SalveSecondaryKind,
        MenderKind::MenderSliceKind => SalveKind::SalveSliceKind,
        MenderKind::MenderCodedKind => SalveKind::SalveCodedKind,
    }
}
