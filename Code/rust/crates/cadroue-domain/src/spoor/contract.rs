use alloc::string::String;

use crate::diary::contract::DiaryExit;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpoorSeverity {
    SpoorSeverityLoading,
    SpoorSeverityInfo,
    SpoorSeverityCaution,
    SpoorSeverityFault,
}

pub trait SpoorPort: Send + Sync {
    fn spoor_record(
        &self,
        spoor_severity: SpoorSeverity,
        spoor_summary: &str,
        spoor_detail: Option<&str>,
    );

    fn spoor_fault_record(
        &self,
        spoor_severity: SpoorSeverity,
        spoor_summary: &str,
        spoor_detail: Option<&str>,
        spoor_exit: Option<DiaryExit>,
    );
}

pub trait SpoorContract {
    fn spoor_summary_check(spoor_summary: &str) -> Result<(), String>;
}
