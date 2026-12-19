pub mod contract;

use alloc::{collections::BTreeSet, string::String, vec::Vec};

use cadroue_domain::docket::DocketEntrance as DocketDomain;
use cadroue_domain::docket::contract::{
    DocketContract as _, SifterAnswer, SifterCase, SifterCondition, SifterFilename, SifterJoin,
    SifterPattern, SifterRule, SifterScope,
};

use self::contract::{
    DocketAnswer, DocketClause, DocketContent, DocketContract, DocketDisposition, DocketFault,
    DocketJoin, DocketRouteDecision, DocketRule, DocketTab,
};

#[derive(Clone)]
pub struct DocketEntrance;

impl DocketEntrance {
    pub(crate) fn docket_entrance_create() -> Self {
        DocketEntrance
    }
}

impl DocketContract for DocketEntrance {
    fn docket_route_resolve(
        &self,
        docket_source: [u8; 16],
        docket_rules: &[DocketRule],
        docket_tabs: &[DocketTab],
        docket_targets: &[[u8; 16]],
        docket_name: &str,
    ) -> DocketRouteDecision {
        let mut docket_history = BTreeSet::new();
        docket_history.insert(docket_source);

        let mut docket_faults = Vec::new();
        let mut docket_current_rules = docket_rules;
        let mut docket_last_target: Option<[u8; 16]> = None;

        loop {
            let docket_rule_list = docket_rules_prepare(
                docket_current_rules.iter().map(|docket_rule| {
                    (
                        docket_rule.docket_rule_target,
                        &docket_rule.docket_rule_content,
                    )
                }),
                docket_targets,
            );
            let docket_raw_answer = DocketDomain::docket_route_read(&docket_rule_list, docket_name);
            let docket_answer = docket_answer_convert(
                docket_raw_answer,
                |docket_index| {
                    docket_current_rules
                        .get(docket_index)
                        .and_then(|docket_rule| docket_rule.docket_rule_target)
                },
                |docket_index| {
                    docket_current_rules
                        .get(docket_index)
                        .map(|docket_rule| &docket_rule.docket_rule_content)
                },
            );
            docket_faults.extend(docket_answer.docket_answer_fault);

            let Some(docket_next_target) = docket_answer.docket_answer_target else {
                let docket_disposition = match docket_last_target {
                    Some(docket_target) => {
                        DocketDisposition::DocketDispositionTarget(docket_target)
                    }
                    None => DocketDisposition::DocketDispositionAbsence,
                };
                return DocketRouteDecision {
                    docket_decision_disposition: docket_disposition,
                    docket_decision_fault: docket_faults,
                };
            };

            if !docket_history.insert(docket_next_target) {
                return DocketRouteDecision {
                    docket_decision_disposition: DocketDisposition::DocketDispositionCycle,
                    docket_decision_fault: docket_faults,
                };
            }

            docket_last_target = Some(docket_next_target);

            let Some(docket_next_rules) = docket_tabs
                .iter()
                .find(|docket_tab| {
                    docket_tab.docket_tab_key == docket_next_target
                        && docket_tab.docket_tab_automation
                })
                .map(|docket_tab| docket_tab.docket_tab_rule.as_slice())
            else {
                return DocketRouteDecision {
                    docket_decision_disposition: DocketDisposition::DocketDispositionTarget(
                        docket_next_target,
                    ),
                    docket_decision_fault: docket_faults,
                };
            };

            docket_current_rules = docket_next_rules;
        }
    }

    fn docket_stage_resolve(
        &self,
        docket_rules: &[([u8; 16], DocketContent)],
        docket_targets: &[[u8; 16]],
        docket_name: &str,
    ) -> DocketAnswer {
        let docket_rule_list = docket_rules_prepare(
            docket_rules
                .iter()
                .map(|(docket_target, docket_content)| (Some(*docket_target), docket_content)),
            docket_targets,
        );
        let docket_raw_answer = DocketDomain::docket_route_read(&docket_rule_list, docket_name);
        docket_answer_convert(
            docket_raw_answer,
            |docket_index| {
                docket_rules
                    .get(docket_index)
                    .map(|(docket_target, _)| *docket_target)
            },
            |docket_index| {
                docket_rules
                    .get(docket_index)
                    .map(|(_, docket_content)| docket_content)
            },
        )
    }
}

fn docket_rules_prepare<'entry>(
    docket_entries: impl Iterator<Item = (Option<[u8; 16]>, &'entry DocketContent)>,
    docket_targets: &[[u8; 16]],
) -> Vec<Option<SifterRule>> {
    docket_entries
        .map(|(docket_target, docket_content)| {
            let docket_target = docket_target?;
            docket_targets
                .contains(&docket_target)
                .then(|| docket_content_convert(docket_content))
        })
        .collect()
}

fn docket_answer_convert<'entry>(
    docket_raw_answer: SifterAnswer,
    docket_target_source: impl Fn(usize) -> Option<[u8; 16]>,
    docket_content_source: impl Fn(usize) -> Option<&'entry DocketContent>,
) -> DocketAnswer {
    let docket_rule_index = docket_raw_answer
        .sifter_answer_route
        .map(|docket_ordinal| docket_ordinal.0);
    let docket_answer_target = docket_rule_index.and_then(docket_target_source);
    let docket_answer_fault = docket_raw_answer
        .sifter_answer_fault
        .into_iter()
        .map(|docket_fault| {
            let docket_pattern = docket_content_source(docket_fault.sifter_fault_ordinal.0)
                .map(docket_pattern_read)
                .unwrap_or_default();
            DocketFault {
                docket_fault_pattern: docket_pattern,
                docket_fault_message: docket_fault.sifter_fault_message,
            }
        })
        .collect();
    DocketAnswer {
        docket_answer_target,
        docket_answer_rule: docket_rule_index,
        docket_answer_fault,
    }
}

fn docket_content_convert(docket_content: &DocketContent) -> SifterRule {
    match docket_content {
        DocketContent::DocketContentRemainder => SifterRule::SifterRuleRemainder,
        DocketContent::DocketContentFilename {
            docket_filename_inclusion,
            docket_filename_prefix,
            docket_filename_end,
            docket_filename_extension,
        } => SifterRule::SifterRuleFilename(SifterFilename {
            sifter_filename_containment: docket_clause_convert(docket_filename_inclusion),
            sifter_filename_prefix: docket_clause_convert(docket_filename_prefix),
            sifter_filename_end: docket_clause_convert(docket_filename_end),
            sifter_filename_extension: docket_clause_convert(docket_filename_extension),
        }),
        DocketContent::DocketContentPattern {
            docket_pattern_regex,
            docket_whole_filename,
        } => SifterRule::SifterRulePattern(SifterPattern {
            sifter_pattern_content: docket_pattern_regex.clone(),
            sifter_pattern_scope: if *docket_whole_filename {
                SifterScope::SifterScopeFilename
            } else {
                SifterScope::SifterScopeStem
            },
        }),
    }
}

fn docket_clause_convert(docket_clause: &DocketClause) -> SifterCondition {
    let docket_case = if docket_clause.docket_clause_case {
        SifterCase::SifterCaseSensitivity
    } else {
        SifterCase::SifterCaseInsensitivity
    };
    let docket_join = match docket_clause.docket_clause_join {
        DocketJoin::DocketJoinAbsence | DocketJoin::DocketJoinConjunction => {
            SifterJoin::SifterJoinConjunction
        }
        DocketJoin::DocketJoinDisjunction => SifterJoin::SifterJoinDisjunction,
    };
    SifterCondition {
        sifter_condition_content: docket_clause.docket_clause_value.clone(),
        sifter_condition_case: docket_case,
        sifter_condition_join: docket_join,
    }
}

fn docket_pattern_read(docket_content: &DocketContent) -> String {
    match docket_content {
        DocketContent::DocketContentPattern {
            docket_pattern_regex,
            ..
        } => docket_pattern_regex.clone(),
        DocketContent::DocketContentFilename { .. } | DocketContent::DocketContentRemainder => {
            String::new()
        }
    }
}
