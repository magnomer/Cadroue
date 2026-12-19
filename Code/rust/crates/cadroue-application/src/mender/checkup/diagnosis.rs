use alloc::{string::String, vec::Vec};
use core::fmt::Write as _;

use cadroue_domain::waybill::contract::{
    CheckupRefusal, PathologistFinding, PathologistKind, PathologistPreservation, PathologistProof,
    PathologistRecovery, WaybillCategory, WaybillDirective, WaybillDossier, WaybillPreservation,
    WaybillTiming, WaybillValidation,
};

use super::super::contract::{
    MenderFinding, MenderKind, MenderPreservation, MenderProof, MenderRecovery, MenderScanRefusal,
};

macro_rules! mender_kind_build {
    ($($mender_left:ident <=> $mender_right:ident),+ $(,)?) => {
        fn mender_kind_convert(mender_kind: MenderKind) -> PathologistKind {
            match mender_kind {
                $(MenderKind::$mender_left => PathologistKind::$mender_right,)+
            }
        }

        fn mender_kind_read(mender_kind: PathologistKind) -> MenderKind {
            match mender_kind {
                $(PathologistKind::$mender_right => MenderKind::$mender_left,)+
            }
        }
    };
}

mender_kind_build! {
    MenderKindContainer <=> PathologistKindContainer,
    MenderKindTruncation <=> PathologistKindTruncation,
    MenderKindTransport <=> PathologistKindTransport,
    MenderKindMetadata <=> PathologistKindMetadata,
    MenderKindIndex <=> PathologistKindIndex,
    MenderKindFraming <=> PathologistKindFraming,
    MenderKindConfiguration <=> PathologistKindConfiguration,
    MenderKindTiming <=> PathologistKindTiming,
    MenderSecondaryKind <=> PathologistSecondaryFault,
    MenderSliceKind <=> PathologistSliceFault,
    MenderCodedKind <=> PathologistCodedFault,
}

pub(super) fn mender_duration_measure(mender_seconds: f64) -> u64 {
    if mender_seconds.is_finite() && mender_seconds > 0.0 {
        (mender_seconds * 1_000.0) as u64
    } else {
        0
    }
}

pub(super) fn mender_refusal_read(mender_refusal: CheckupRefusal) -> MenderScanRefusal {
    match mender_refusal {
        CheckupRefusal::CheckupRefusalCancellation => MenderScanRefusal::MenderScanCancellation,
        CheckupRefusal::CheckupRefusalFailure(mender_reason) => {
            MenderScanRefusal::MenderScanFailure(mender_reason)
        }
    }
}

pub(super) fn mender_reading_resolve(
    mender_opening: bool,
    mender_findings: Vec<PathologistFinding>,
    mender_directive: WaybillDirective,
    mender_timing: WaybillTiming,
) -> Result<(Vec<PathologistFinding>, Vec<WaybillDossier>), CheckupRefusal> {
    if !mender_opening && mender_findings.is_empty() {
        return Err(CheckupRefusal::CheckupRefusalFailure(String::from(
            "Diagnosis source could not be opened.",
        )));
    }
    let mender_dossiers = mender_findings
        .iter()
        .map(|mender_finding| {
            mender_finding_convert(mender_finding, mender_directive, mender_timing)
        })
        .collect();
    Ok((mender_findings, mender_dossiers))
}

pub(super) fn mender_findings_build(mender_findings: &[PathologistFinding]) -> Vec<MenderFinding> {
    mender_findings.iter().map(mender_finding_build).collect()
}

pub(super) fn mender_kinds_convert(mender_kinds: &[MenderKind]) -> Vec<PathologistKind> {
    mender_kinds
        .iter()
        .copied()
        .map(mender_kind_convert)
        .collect()
}

fn mender_finding_build(mender_finding: &PathologistFinding) -> MenderFinding {
    use MenderPreservation::*;
    use MenderRecovery::*;
    use PathologistPreservation::*;
    use PathologistRecovery::*;
    let mender_restoration = match mender_finding.pathologist_finding_restoration {
        PathologistFullRestoration => MenderFullRestoration,
        PathologistPrefixRestoration => MenderPrefixRestoration,
        PathologistDerivedRestoration => MenderDerivedRestoration,
        PathologistLossyRestoration => MenderLossyRestoration,
        PathologistUnresolvedRestoration => MenderUnresolvedRestoration,
    };
    let mender_preservation = match mender_finding.pathologist_finding_preservation {
        PathologistExactPreservation => MenderExactPreservation,
        PathologistPreservationPacket => MenderPreservationPacket,
        PathologistCodedPreservation => MenderCodedPreservation,
        PathologistPreservationLoss => MenderPreservationLoss,
    };
    let mender_proof = mender_finding
        .pathologist_finding_proof
        .iter()
        .map(|mender_item| match *mender_item {
            PathologistProof::PathologistProofByte(mender_byte) => {
                MenderProof::MenderProofByte(mender_byte)
            }
            PathologistProof::PathologistProofStream(mender_stream) => {
                MenderProof::MenderProofStream(mender_stream)
            }
            PathologistProof::PathologistProofCount(mender_count, mender_total) => {
                MenderProof::MenderProofCount(mender_count, mender_total)
            }
        })
        .collect();
    MenderFinding {
        mender_finding_kind: mender_kind_read(mender_finding.pathologist_finding_kind),
        mender_finding_restoration: mender_restoration,
        mender_finding_preservation: mender_preservation,
        mender_finding_proof: mender_proof,
        mender_finding_evidence: mender_evidence_format(&mender_finding.pathologist_finding_proof),
        mender_finding_prefix: mender_restoration == MenderPrefixRestoration,
    }
}

fn mender_evidence_format(mender_proofs: &[PathologistProof]) -> String {
    let mut mender_output = String::new();
    for (mender_index, mender_proof) in mender_proofs.iter().enumerate() {
        if mender_index > 0 {
            mender_output.push_str(", ");
        }
        match *mender_proof {
            PathologistProof::PathologistProofByte(mender_byte) => {
                let _ = write!(mender_output, "byte {mender_byte}");
            }
            PathologistProof::PathologistProofStream(mender_stream) => {
                let _ = write!(mender_output, "stream {mender_stream}");
            }
            PathologistProof::PathologistProofCount(mender_count, mender_total) => {
                let _ = write!(mender_output, "{mender_count}/{mender_total}");
            }
        }
    }
    mender_output
}

fn mender_finding_convert(
    mender_finding: &PathologistFinding,
    mender_directive: WaybillDirective,
    mender_timing: WaybillTiming,
) -> WaybillDossier {
    WaybillDossier {
        dossier_kind: mender_finding.pathologist_finding_kind,
        dossier_category: mender_category_read(mender_finding.pathologist_finding_kind),
        dossier_preservation: mender_preservation_read(
            mender_finding.pathologist_finding_preservation,
        ),
        dossier_validation: WaybillValidation::WaybillValidationAbsence,
        dossier_recovery: mender_finding.pathologist_finding_restoration,
        dossier_confidence: 1.0,
        dossier_evidence: mender_evidence_format(&mender_finding.pathologist_finding_proof),
        dossier_offset: mender_finding
            .pathologist_finding_proof
            .iter()
            .find_map(|mender_proof| match mender_proof {
                PathologistProof::PathologistProofByte(mender_byte) => Some(*mender_byte),
                _ => None,
            }),
        dossier_directive: mender_directive_read(mender_finding, mender_directive),
        dossier_timing: mender_timing_read(mender_finding.pathologist_finding_kind, mender_timing),
    }
}

fn mender_directive_read(
    mender_finding: &PathologistFinding,
    mender_directive: WaybillDirective,
) -> WaybillDirective {
    use WaybillDirective::*;
    match mender_finding.pathologist_finding_kind {
        PathologistKind::PathologistKindFraming => match mender_directive {
            WaybillStandardAnnex | WaybillEfficiencyAnnex => mender_directive,
            _ => WaybillDirectiveAbsence,
        },
        PathologistKind::PathologistKindConfiguration => match mender_directive {
            WaybillDirectiveExtraction | WaybillDirectiveDump => mender_directive,
            _ if mender_finding.pathologist_finding_preservation
                == PathologistPreservation::PathologistCodedPreservation =>
            {
                WaybillDirectiveExtraction
            }
            _ => WaybillDirectiveDump,
        },
        _ => WaybillDirectiveAbsence,
    }
}

fn mender_timing_read(mender_kind: PathologistKind, mender_timing: WaybillTiming) -> WaybillTiming {
    match mender_kind {
        PathologistKind::PathologistKindTiming => {
            if mender_timing == WaybillTiming::default() {
                WaybillTiming {
                    waybill_timing_presentation: true,
                    ..WaybillTiming::default()
                }
            } else {
                mender_timing
            }
        }
        PathologistKind::PathologistCodedFault => mender_timing,
        _ => WaybillTiming::default(),
    }
}

fn mender_category_read(mender_kind: PathologistKind) -> WaybillCategory {
    use PathologistKind::*;
    use WaybillCategory::*;
    match mender_kind {
        PathologistKindContainer => WaybillCategoryContainer,
        PathologistKindTruncation => WaybillCategoryTruncation,
        PathologistKindTransport => WaybillCategoryTransport,
        PathologistKindMetadata => WaybillCategoryMetadata,
        PathologistKindIndex => WaybillCategoryIndex,
        PathologistKindFraming => WaybillCategoryPacket,
        PathologistKindConfiguration => WaybillCategoryConfiguration,
        PathologistKindTiming => WaybillCategoryTimeline,
        PathologistSecondaryFault => WaybillSecondaryCategory,
        PathologistSliceFault | PathologistCodedFault => WaybillRecodedCategory,
    }
}

fn mender_preservation_read(mender_preservation: PathologistPreservation) -> WaybillPreservation {
    use PathologistPreservation::*;
    use WaybillPreservation::*;
    match mender_preservation {
        PathologistExactPreservation => WaybillExactPreservation,
        PathologistPreservationPacket => WaybillPreservationPacket,
        PathologistCodedPreservation => WaybillCodedPreservation,
        PathologistPreservationLoss => WaybillPreservationLoss,
    }
}
