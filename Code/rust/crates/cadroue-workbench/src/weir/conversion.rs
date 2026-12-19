use alloc::vec::Vec;
use cadroue_application::docket::contract::{
    DocketAnswer, DocketClause, DocketContent, DocketDisposition, DocketFault, DocketJoin,
    DocketRouteDecision, DocketRule, DocketTab,
};

use crate::weir::contract::{
    WeirAnswer, WeirClause, WeirContent, WeirDisposition, WeirFault, WeirJoin, WeirRouteDecision,
    WeirRule, WeirTab,
};

pub(super) fn weir_rules_convert(weir_rules: &[WeirRule]) -> Vec<DocketRule> {
    weir_rules
        .iter()
        .map(|weir_rule| DocketRule {
            docket_rule_target: weir_rule.weir_rule_target,
            docket_rule_content: weir_content_convert(&weir_rule.weir_rule_content),
        })
        .collect()
}

pub(super) fn weir_tabs_convert(weir_tabs: &[WeirTab]) -> Vec<DocketTab> {
    weir_tabs
        .iter()
        .map(|weir_tab| DocketTab {
            docket_tab_key: weir_tab.weir_tab_key,
            docket_tab_automation: weir_tab.weir_tab_automation,
            docket_tab_rule: weir_rules_convert(&weir_tab.weir_tab_rule),
        })
        .collect()
}

pub(super) fn weir_stage_convert(
    weir_rules: &[([u8; 16], WeirContent)],
) -> Vec<([u8; 16], DocketContent)> {
    weir_rules
        .iter()
        .map(|(weir_key, weir_content)| (*weir_key, weir_content_convert(weir_content)))
        .collect()
}

pub(super) fn weir_decision_convert(docket_decision: DocketRouteDecision) -> WeirRouteDecision {
    let weir_decision_disposition = match docket_decision.docket_decision_disposition {
        DocketDisposition::DocketDispositionTarget(weir_target) => {
            WeirDisposition::WeirDispositionTarget(weir_target)
        }
        DocketDisposition::DocketDispositionAbsence => WeirDisposition::WeirDispositionAbsence,
        DocketDisposition::DocketDispositionCycle => WeirDisposition::WeirDispositionCycle,
    };
    WeirRouteDecision {
        weir_decision_disposition,
        weir_decision_fault: weir_faults_convert(docket_decision.docket_decision_fault),
    }
}

pub(super) fn weir_answer_convert(docket_answer: DocketAnswer) -> WeirAnswer {
    WeirAnswer {
        weir_answer_target: docket_answer.docket_answer_target,
        weir_answer_fault: weir_faults_convert(docket_answer.docket_answer_fault),
    }
}

fn weir_content_convert(weir_content: &WeirContent) -> DocketContent {
    match weir_content {
        WeirContent::WeirContentFilename {
            weir_filename_inclusion,
            weir_filename_prefix,
            weir_filename_end,
            weir_filename_extension,
        } => DocketContent::DocketContentFilename {
            docket_filename_inclusion: weir_clause_convert(weir_filename_inclusion),
            docket_filename_prefix: weir_clause_convert(weir_filename_prefix),
            docket_filename_end: weir_clause_convert(weir_filename_end),
            docket_filename_extension: weir_clause_convert(weir_filename_extension),
        },
        WeirContent::WeirContentPattern {
            weir_pattern_regex,
            weir_whole_filename,
        } => DocketContent::DocketContentPattern {
            docket_pattern_regex: weir_pattern_regex.clone(),
            docket_whole_filename: *weir_whole_filename,
        },
        WeirContent::WeirContentRemainder => DocketContent::DocketContentRemainder,
    }
}

fn weir_clause_convert(weir_clause: &WeirClause) -> DocketClause {
    let docket_clause_join = match weir_clause.weir_clause_join {
        WeirJoin::WeirJoinAbsence => DocketJoin::DocketJoinAbsence,
        WeirJoin::WeirJoinConjunction => DocketJoin::DocketJoinConjunction,
        WeirJoin::WeirJoinDisjunction => DocketJoin::DocketJoinDisjunction,
    };
    DocketClause {
        docket_clause_value: weir_clause.weir_clause_value.clone(),
        docket_clause_case: weir_clause.weir_clause_case,
        docket_clause_join,
    }
}

fn weir_faults_convert(docket_faults: Vec<DocketFault>) -> Vec<WeirFault> {
    docket_faults
        .into_iter()
        .map(|docket_fault| WeirFault {
            weir_fault_pattern: docket_fault.docket_fault_pattern,
            weir_fault_message: docket_fault.docket_fault_message,
        })
        .collect()
}
