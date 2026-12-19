use alloc::vec::Vec;

use crate::waybill::contract::{
    DiagnosisFacts, PathologistFinding, PathologistKind, WaybillDossier,
};

pub(in crate::waybill) trait PathologistContract {
    fn pathologist_finding_resolve(diagnosis_facts: DiagnosisFacts) -> Vec<PathologistFinding>;
    fn pathologist_finding_select(
        pathologist_findings: Vec<PathologistFinding>,
        pathologist_kinds: &[PathologistKind],
    ) -> Vec<PathologistFinding>;
    fn pathologist_finding_sort(waybill_dossiers: &[WaybillDossier]) -> Vec<WaybillDossier>;
}
