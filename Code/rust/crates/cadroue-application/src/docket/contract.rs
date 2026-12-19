use alloc::{string::String, vec::Vec};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DocketJoin {
    DocketJoinAbsence,
    DocketJoinConjunction,
    DocketJoinDisjunction,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocketClause {
    pub docket_clause_value: String,
    pub docket_clause_case: bool,
    pub docket_clause_join: DocketJoin,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DocketContent {
    DocketContentFilename {
        docket_filename_inclusion: DocketClause,
        docket_filename_prefix: DocketClause,
        docket_filename_end: DocketClause,
        docket_filename_extension: DocketClause,
    },
    DocketContentPattern {
        docket_pattern_regex: String,
        docket_whole_filename: bool,
    },
    DocketContentRemainder,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocketRule {
    pub docket_rule_target: Option<[u8; 16]>,
    pub docket_rule_content: DocketContent,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocketTab {
    pub docket_tab_key: [u8; 16],
    pub docket_tab_automation: bool,
    pub docket_tab_rule: Vec<DocketRule>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocketFault {
    pub docket_fault_pattern: String,
    pub docket_fault_message: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocketAnswer {
    pub docket_answer_target: Option<[u8; 16]>,
    pub docket_answer_rule: Option<usize>,
    pub docket_answer_fault: Vec<DocketFault>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DocketDisposition {
    DocketDispositionTarget([u8; 16]),
    DocketDispositionAbsence,
    DocketDispositionCycle,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocketRouteDecision {
    pub docket_decision_disposition: DocketDisposition,
    pub docket_decision_fault: Vec<DocketFault>,
}

pub trait DocketContract {
    fn docket_route_resolve(
        &self,
        docket_source: [u8; 16],
        docket_rules: &[DocketRule],
        docket_tabs: &[DocketTab],
        docket_targets: &[[u8; 16]],
        docket_name: &str,
    ) -> DocketRouteDecision;

    fn docket_stage_resolve(
        &self,
        docket_rules: &[([u8; 16], DocketContent)],
        docket_targets: &[[u8; 16]],
        docket_name: &str,
    ) -> DocketAnswer;
}
