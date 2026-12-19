pub mod contract;

use alloc::sync::Arc;

use cadroue_domain::diary::contract::{DiaryExit, DiaryKind, DiaryStorePort};
use cadroue_domain::spoor::contract::{SpoorContract as _, SpoorPort, SpoorSeverity};

use crate::spoor::contract::{SpoorContract, SpoorLevel, SpoorWorldPort};

pub struct SpoorEntrance {
    spoor_entrance_world: Arc<dyn SpoorWorldPort>,
    diary_store_port: Arc<dyn DiaryStorePort>,
}

impl SpoorContract for SpoorEntrance {
    fn spoor_entrance_create(
        spoor_world: Arc<dyn SpoorWorldPort>,
        diary_store_port: Arc<dyn DiaryStorePort>,
    ) -> Self {
        SpoorEntrance {
            spoor_entrance_world: spoor_world,
            diary_store_port,
        }
    }
}

impl SpoorPort for SpoorEntrance {
    fn spoor_record(
        &self,
        spoor_severity: SpoorSeverity,
        spoor_summary: &str,
        spoor_detail: Option<&str>,
    ) {
        self.spoor_fault_record(spoor_severity, spoor_summary, spoor_detail, None);
    }

    fn spoor_fault_record(
        &self,
        spoor_severity: SpoorSeverity,
        spoor_summary: &str,
        spoor_detail: Option<&str>,
        spoor_exit: Option<DiaryExit>,
    ) {
        if cadroue_domain::spoor::SpoorEntrance::spoor_summary_check(spoor_summary).is_err() {
            return;
        }
        let (spoor_level, diary_kind) = match spoor_severity {
            SpoorSeverity::SpoorSeverityLoading => {
                (SpoorLevel::SpoorLevelInfo, DiaryKind::DiaryKindLoading)
            }
            SpoorSeverity::SpoorSeverityInfo => {
                (SpoorLevel::SpoorLevelInfo, DiaryKind::DiaryKindInfo)
            }
            SpoorSeverity::SpoorSeverityCaution => {
                (SpoorLevel::SpoorLevelCaution, DiaryKind::DiaryKindCaution)
            }
            SpoorSeverity::SpoorSeverityFault => {
                (SpoorLevel::SpoorLevelFault, DiaryKind::DiaryKindFault)
            }
        };
        self.diary_store_port.diary_fault_record(
            diary_kind,
            spoor_summary,
            spoor_detail,
            None,
            spoor_exit,
        );
        self.spoor_entrance_world
            .spoor_record(spoor_level, spoor_summary, spoor_detail);
    }
}
