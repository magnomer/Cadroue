use alloc::{string::String, vec::Vec};

use cadroue_domain::cache::contract::CacheStamp;
use cadroue_domain::waybill::contract::{
    CheckupReading, CheckupRefusal, DiagnosisFacts, PathologistFinding, PathologistKind,
    WaybillDossier,
};

use super::super::contract::{
    MenderFinding, MenderKind, MenderScanAnswer, MenderScanOrder, MenderScanRefusal,
};

pub(in crate::mender) trait CheckupPort {
    fn checkup_stamp_read(
        &self,
        checkup_path: &str,
        checkup_duration: u64,
    ) -> Result<CacheStamp, String>;

    fn checkup_entry_read(&self, checkup_seal: &CacheStamp) -> Result<Option<Vec<u8>>, String>;

    fn checkup_entry_save(
        &self,
        checkup_seal: &CacheStamp,
        checkup_bytes: &[u8],
    ) -> Result<bool, String>;

    fn checkup_source_scan(
        &self,
        checkup_encoder: &str,
        checkup_probe: &str,
        checkup_path: &str,
        checkup_gate: &(dyn Fn() -> bool + Send + Sync),
    ) -> Result<CheckupReading, CheckupRefusal>;

    fn checkup_finding_resolve(&self, checkup_facts: DiagnosisFacts) -> Vec<PathologistFinding>;

    fn checkup_finding_select(
        &self,
        checkup_findings: Vec<PathologistFinding>,
        checkup_kinds: &[PathologistKind],
    ) -> Vec<PathologistFinding>;
}

pub(in crate::mender) trait CheckupContract {
    fn checkup_finding_read(
        &self,
        checkup_port: &dyn CheckupPort,
        checkup_path: &str,
        checkup_duration: f64,
        checkup_kinds: &[MenderKind],
    ) -> Option<Vec<MenderFinding>>;

    fn checkup_finding_scan(
        &self,
        checkup_port: &dyn CheckupPort,
        checkup_order: &MenderScanOrder,
        checkup_gate: &(dyn Fn() -> bool + Send + Sync),
        checkup_progress: &mut dyn FnMut(f64),
    ) -> Result<MenderScanAnswer, MenderScanRefusal>;

    fn checkup_reading_scan(
        &self,
        checkup_port: &dyn CheckupPort,
        checkup_encoder: &str,
        checkup_probe: &str,
        checkup_path: &str,
        checkup_gate: &(dyn Fn() -> bool + Send + Sync),
    ) -> Result<(Vec<PathologistFinding>, Vec<WaybillDossier>), CheckupRefusal>;
}
