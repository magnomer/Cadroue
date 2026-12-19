pub mod contract;

use alloc::sync::Arc;

use cadroue_domain::diary::contract::DiaryExit as DomainExit;
use cadroue_domain::spoor::contract::SpoorSeverity as DomainSeverity;
use cadroue_domain::supply::DomainSupply;

use crate::diary::contract::DiaryExit;

use self::contract::{SpoorContract, SpoorSeverity};

#[derive(Clone)]
pub struct SpoorEntrance {
    spoor_entrance_supply: Arc<DomainSupply>,
}

impl SpoorEntrance {
    pub(crate) fn spoor_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        SpoorEntrance {
            spoor_entrance_supply: domain_supply,
        }
    }
}

impl SpoorContract for SpoorEntrance {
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
        let domain_severity = match spoor_severity {
            SpoorSeverity::SpoorSeverityLoading => DomainSeverity::SpoorSeverityLoading,
            SpoorSeverity::SpoorSeverityInfo => DomainSeverity::SpoorSeverityInfo,
            SpoorSeverity::SpoorSeverityCaution => DomainSeverity::SpoorSeverityCaution,
            SpoorSeverity::SpoorSeverityFault => DomainSeverity::SpoorSeverityFault,
        };
        let domain_exit = spoor_exit.map(|spoor_item| DomainExit {
            diary_exit_code: spoor_item.diary_exit_code,
            diary_exit_key: spoor_item.diary_exit_key,
            diary_exit_symbol: spoor_item.diary_exit_symbol,
            diary_exit_visibility: spoor_item.diary_exit_visibility,
        });
        self.spoor_entrance_supply.spoor_port.spoor_fault_record(
            domain_severity,
            spoor_summary,
            spoor_detail,
            domain_exit,
        );
    }
}
