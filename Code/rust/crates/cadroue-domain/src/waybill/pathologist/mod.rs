mod contract;
mod finding;

use alloc::vec::Vec;

use crate::waybill::contract::{
    DiagnosisFacts, PathologistFinding, PathologistKind, WaybillDossier,
};

pub(super) use self::contract::PathologistContract;

pub(super) struct PathologistEntrance;

impl PathologistContract for PathologistEntrance {
    fn pathologist_finding_resolve(diagnosis_facts: DiagnosisFacts) -> Vec<PathologistFinding> {
        finding::pathologist_finding_resolve(diagnosis_facts)
    }

    fn pathologist_finding_select(
        pathologist_findings: Vec<PathologistFinding>,
        pathologist_kinds: &[PathologistKind],
    ) -> Vec<PathologistFinding> {
        finding::pathologist_finding_select(pathologist_findings, pathologist_kinds)
    }

    fn pathologist_finding_sort(waybill_dossiers: &[WaybillDossier]) -> Vec<WaybillDossier> {
        finding::pathologist_finding_sort(waybill_dossiers)
    }
}
