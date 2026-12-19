pub(super) mod contract;
mod diagnosis;
mod storage;

use alloc::vec::Vec;

use cadroue_domain::waybill::contract::{CheckupRefusal, PathologistFinding, WaybillDossier};

use self::contract::{CheckupContract, CheckupPort};
use self::diagnosis::{
    mender_duration_measure, mender_findings_build, mender_kinds_convert, mender_reading_resolve,
    mender_refusal_read,
};
use self::storage::{mender_stored_format, mender_stored_parse};
use super::contract::{
    MenderFinding, MenderKind, MenderScanAnswer, MenderScanOrder, MenderScanRefusal,
};

#[derive(Clone, Copy, Default)]
pub(super) struct CheckupEntrance;

impl CheckupEntrance {
    pub(super) fn checkup_entrance_create() -> Self {
        Self
    }
}

impl CheckupContract for CheckupEntrance {
    fn checkup_finding_read(
        &self,
        checkup_port: &dyn CheckupPort,
        checkup_path: &str,
        checkup_duration: f64,
        checkup_kinds: &[MenderKind],
    ) -> Option<Vec<MenderFinding>> {
        let checkup_milliseconds = mender_duration_measure(checkup_duration);
        let checkup_seal = checkup_port
            .checkup_stamp_read(checkup_path, checkup_milliseconds)
            .ok()?;
        let checkup_bytes = checkup_port.checkup_entry_read(&checkup_seal).ok()??;
        mender_stored_parse(&checkup_bytes, checkup_kinds)
    }

    fn checkup_finding_scan(
        &self,
        checkup_port: &dyn CheckupPort,
        checkup_order: &MenderScanOrder,
        checkup_gate: &(dyn Fn() -> bool + Send + Sync),
        checkup_progress: &mut dyn FnMut(f64),
    ) -> Result<MenderScanAnswer, MenderScanRefusal> {
        if checkup_gate() {
            return Err(MenderScanRefusal::MenderScanCancellation);
        }
        let checkup_duration = mender_duration_measure(checkup_order.mender_scan_duration);
        let checkup_stamp = checkup_port
            .checkup_stamp_read(&checkup_order.mender_scan_path, checkup_duration)
            .ok();
        if !checkup_order.mender_scan_force
            && let Some(checkup_seal) = checkup_stamp.as_ref()
            && let Ok(Some(checkup_bytes)) = checkup_port.checkup_entry_read(checkup_seal)
            && let Some(checkup_list) =
                mender_stored_parse(&checkup_bytes, &checkup_order.mender_scan_kinds)
        {
            checkup_progress(1.0);
            return Ok(MenderScanAnswer {
                mender_scan_findings: checkup_list,
                mender_scan_storage: true,
                mender_save_failure: None,
            });
        }
        checkup_progress(0.0);
        let (checkup_findings, _) = self
            .checkup_reading_scan(
                checkup_port,
                &checkup_order.mender_scan_encoder,
                &checkup_order.mender_scan_probe,
                &checkup_order.mender_scan_path,
                checkup_gate,
            )
            .map_err(mender_refusal_read)?;
        let checkup_save_failure = checkup_stamp.as_ref().and_then(|checkup_seal| {
            let checkup_entries = mender_findings_build(&checkup_findings);
            let checkup_bytes = mender_stored_format(&checkup_entries);
            checkup_port
                .checkup_entry_save(checkup_seal, &checkup_bytes)
                .err()
        });
        let checkup_kinds = mender_kinds_convert(&checkup_order.mender_scan_kinds);
        let checkup_selection = mender_findings_build(
            &checkup_port.checkup_finding_select(checkup_findings, &checkup_kinds),
        );
        checkup_progress(1.0);
        Ok(MenderScanAnswer {
            mender_scan_findings: checkup_selection,
            mender_scan_storage: false,
            mender_save_failure: checkup_save_failure,
        })
    }

    fn checkup_reading_scan(
        &self,
        checkup_port: &dyn CheckupPort,
        checkup_encoder: &str,
        checkup_probe: &str,
        checkup_path: &str,
        checkup_gate: &(dyn Fn() -> bool + Send + Sync),
    ) -> Result<(Vec<PathologistFinding>, Vec<WaybillDossier>), CheckupRefusal> {
        if checkup_gate() {
            return Err(CheckupRefusal::CheckupRefusalCancellation);
        }
        let checkup_reading = checkup_port.checkup_source_scan(
            checkup_encoder,
            checkup_probe,
            checkup_path,
            checkup_gate,
        )?;
        mender_reading_resolve(
            checkup_reading
                .checkup_reading_facts
                .diagnosis_opened_facts
                .is_some(),
            checkup_port.checkup_finding_resolve(checkup_reading.checkup_reading_facts),
            checkup_reading.checkup_reading_directive,
            checkup_reading.checkup_reading_timing,
        )
    }
}
