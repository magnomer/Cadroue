use alloc::{vec, vec::Vec};

use crate::waybill::contract::{
    DiagnosisFacts, DiagnosisFault, DiagnosisIndex, DiagnosisTruncation, PathologistFinding,
    PathologistKind, PathologistPreservation, PathologistProof, PathologistRecovery,
    PathologistTraversal, WaybillDossier,
};

fn pathologist_proof_read(pathologist_fault: DiagnosisFault) -> Vec<PathologistProof> {
    match pathologist_fault {
        DiagnosisFault::PathologistUnknownLocation => Vec::new(),
        DiagnosisFault::DiagnosisFaultByte(pathologist_byte) => {
            vec![PathologistProof::PathologistProofByte(pathologist_byte)]
        }
    }
}

fn pathologist_finding_build(
    pathologist_finding_kind: PathologistKind,
    pathologist_finding_restoration: PathologistRecovery,
    pathologist_finding_preservation: PathologistPreservation,
    pathologist_finding_proof: Vec<PathologistProof>,
) -> PathologistFinding {
    PathologistFinding {
        pathologist_finding_kind,
        pathologist_finding_restoration,
        pathologist_finding_preservation,
        pathologist_finding_proof,
    }
}

fn pathologist_truncation_resolve(
    diagnosis_truncation: DiagnosisTruncation,
) -> Option<PathologistFinding> {
    match diagnosis_truncation {
        DiagnosisTruncation::DiagnosisTruncationAbsence => None,
        DiagnosisTruncation::DiagnosisTruncationTail(pathologist_fault) => {
            Some(pathologist_finding_build(
                PathologistKind::PathologistKindTruncation,
                PathologistRecovery::PathologistPrefixRestoration,
                PathologistPreservation::PathologistPreservationLoss,
                pathologist_proof_read(pathologist_fault),
            ))
        }
        DiagnosisTruncation::DiagnosisFinalTruncation => Some(pathologist_finding_build(
            PathologistKind::PathologistKindTruncation,
            PathologistRecovery::PathologistDerivedRestoration,
            PathologistPreservation::PathologistPreservationPacket,
            Vec::new(),
        )),
    }
}

fn pathologist_index_resolve(diagnosis_index: DiagnosisIndex) -> Option<DiagnosisFault> {
    match (
        diagnosis_index.pathologist_address_result,
        diagnosis_index.diagnosis_index_traversal,
        diagnosis_index.diagnosis_index_boundary,
    ) {
        (
            Some(pathologist_fault),
            PathologistTraversal::PathologistTraversalSuccess
            | PathologistTraversal::PathologistSequentialFault,
            _,
        ) => Some(pathologist_fault),
        (None, _, Some(pathologist_fault)) => Some(pathologist_fault),
        _ => None,
    }
}

pub(super) fn pathologist_finding_resolve(
    diagnosis_facts: DiagnosisFacts,
) -> Vec<PathologistFinding> {
    let pathologist_truncation =
        pathologist_truncation_resolve(diagnosis_facts.diagnosis_truncation);
    let pathologist_container = diagnosis_facts
        .diagnosis_container
        .map(|pathologist_fault| {
            pathologist_finding_build(
                PathologistKind::PathologistKindContainer,
                PathologistRecovery::PathologistFullRestoration,
                PathologistPreservation::PathologistPreservationPacket,
                pathologist_proof_read(pathologist_fault),
            )
        });
    let Some(diagnosis_opened_facts) = diagnosis_facts.diagnosis_opened_facts else {
        return pathologist_truncation
            .or(pathologist_container)
            .into_iter()
            .collect();
    };

    let mut pathologist_findings = Vec::new();
    pathologist_findings.extend(pathologist_container);
    pathologist_findings.extend(pathologist_truncation);

    let pathologist_single_faults = [
        (
            diagnosis_opened_facts.diagnosis_opened_carriage,
            PathologistKind::PathologistKindTransport,
            PathologistRecovery::PathologistFullRestoration,
            PathologistPreservation::PathologistPreservationPacket,
        ),
        (
            pathologist_index_resolve(diagnosis_opened_facts.diagnosis_opened_index),
            PathologistKind::PathologistKindIndex,
            PathologistRecovery::PathologistDerivedRestoration,
            PathologistPreservation::PathologistPreservationPacket,
        ),
        (
            diagnosis_opened_facts.diagnosis_opened_framing,
            PathologistKind::PathologistKindFraming,
            PathologistRecovery::PathologistFullRestoration,
            PathologistPreservation::PathologistCodedPreservation,
        ),
        (
            diagnosis_opened_facts.diagnosis_opened_configuration,
            PathologistKind::PathologistKindConfiguration,
            PathologistRecovery::PathologistDerivedRestoration,
            if diagnosis_opened_facts.diagnosis_configuration_storage {
                PathologistPreservation::PathologistCodedPreservation
            } else {
                PathologistPreservation::PathologistPreservationPacket
            },
        ),
    ];

    for (pathologist_fault, pathologist_kind, pathologist_restoration, pathologist_preservation) in
        pathologist_single_faults
    {
        if let Some(pathologist_fault) = pathologist_fault {
            pathologist_findings.push(pathologist_finding_build(
                pathologist_kind,
                pathologist_restoration,
                pathologist_preservation,
                pathologist_proof_read(pathologist_fault),
            ));
        }
        if pathologist_kind == PathologistKind::PathologistKindTransport
            && let Some(pathologist_declared_count) = diagnosis_opened_facts
                .diagnosis_opened_metadata
                .diagnosis_declared_count
            && pathologist_declared_count
                != diagnosis_opened_facts
                    .diagnosis_opened_metadata
                    .diagnosis_observed_count
        {
            pathologist_findings.push(pathologist_finding_build(
                PathologistKind::PathologistKindMetadata,
                PathologistRecovery::PathologistDerivedRestoration,
                PathologistPreservation::PathologistPreservationPacket,
                vec![PathologistProof::PathologistProofCount(
                    pathologist_declared_count,
                    diagnosis_opened_facts
                        .diagnosis_opened_metadata
                        .diagnosis_observed_count,
                )],
            ));
        }
    }

    if !diagnosis_opened_facts.diagnosis_timing_streams.is_empty() {
        pathologist_findings.push(pathologist_finding_build(
            PathologistKind::PathologistKindTiming,
            PathologistRecovery::PathologistDerivedRestoration,
            PathologistPreservation::PathologistPreservationPacket,
            diagnosis_opened_facts
                .diagnosis_timing_streams
                .into_iter()
                .map(PathologistProof::PathologistProofStream)
                .collect(),
        ));
    }

    if diagnosis_opened_facts.diagnosis_secondary_damage {
        pathologist_findings.push(pathologist_finding_build(
            PathologistKind::PathologistSecondaryFault,
            PathologistRecovery::PathologistFullRestoration,
            PathologistPreservation::PathologistPreservationPacket,
            Vec::new(),
        ));
    }

    if diagnosis_opened_facts.diagnosis_slice_damage {
        pathologist_findings.push(pathologist_finding_build(
            PathologistKind::PathologistSliceFault,
            PathologistRecovery::PathologistUnresolvedRestoration,
            PathologistPreservation::PathologistExactPreservation,
            Vec::new(),
        ));
    }

    let pathologist_coded_suppression = pathologist_findings.iter().any(|pathologist_finding| {
        matches!(
            pathologist_finding.pathologist_finding_kind,
            PathologistKind::PathologistKindContainer
                | PathologistKind::PathologistKindTruncation
                | PathologistKind::PathologistKindTransport
                | PathologistKind::PathologistKindFraming
                | PathologistKind::PathologistKindConfiguration
                | PathologistKind::PathologistSliceFault
        )
    });
    if !pathologist_coded_suppression && diagnosis_opened_facts.diagnosis_coded_damage {
        pathologist_findings.push(pathologist_finding_build(
            PathologistKind::PathologistCodedFault,
            PathologistRecovery::PathologistLossyRestoration,
            PathologistPreservation::PathologistPreservationLoss,
            Vec::new(),
        ));
    }

    pathologist_findings
}

pub(super) fn pathologist_finding_select(
    mut pathologist_findings: Vec<PathologistFinding>,
    pathologist_kinds: &[PathologistKind],
) -> Vec<PathologistFinding> {
    if !pathologist_kinds.is_empty() {
        pathologist_findings.retain(|pathologist_finding| {
            pathologist_kinds.contains(&pathologist_finding.pathologist_finding_kind)
        });
    }
    pathologist_findings
}

pub(super) fn pathologist_finding_sort(waybill_dossiers: &[WaybillDossier]) -> Vec<WaybillDossier> {
    let mut pathologist_dossiers: Vec<WaybillDossier> = waybill_dossiers
        .iter()
        .filter(|pathologist_item| {
            pathologist_item.dossier_kind != PathologistKind::PathologistSliceFault
                && pathologist_item.dossier_recovery
                    != PathologistRecovery::PathologistUnresolvedRestoration
        })
        .cloned()
        .collect();

    pathologist_dossiers.sort_by_key(|pathologist_item| {
        (
            pathologist_item.dossier_category,
            pathologist_item.dossier_preservation,
            pathologist_item.dossier_kind,
        )
    });

    pathologist_dossiers
}
