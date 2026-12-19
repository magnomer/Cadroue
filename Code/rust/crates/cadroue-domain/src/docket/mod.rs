pub mod contract;

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use regex_automata::nfa::thompson::{Config, WhichCaptures, pikevm::PikeVM};

use crate::docket::contract::{
    DocketContract, SifterAnswer, SifterCase, SifterCondition, SifterFault, SifterFilename,
    SifterJoin, SifterOrdinal, SifterRule, SifterScope,
};

const SCRUTINEER_MATCHER_LIMIT: usize = 10 * (1 << 20);
const SIFTER_CASE_FOLD: &str = "(?i)";

#[allow(clippy::enum_variant_names)]
#[derive(Clone, Copy)]
enum SifterTest {
    SifterTestContainment,
    SifterTestPrefix,
    SifterTestEnd,
    SifterTestExtension,
}

pub struct DocketEntrance;

impl DocketContract for DocketEntrance {
    fn docket_route_read(docket_rules: &[Option<SifterRule>], docket_name: &str) -> SifterAnswer {
        let sifter_filename = docket_name
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or(docket_name);
        let sifter_name_stem = match sifter_filename.rsplit_once('.') {
            Some((sifter_stem, _)) => sifter_stem,
            None => sifter_filename,
        };
        let mut sifter_folded_filename: Option<String> = None;
        let mut sifter_faults = Vec::new();
        let mut sifter_remainder = None;

        for (sifter_rule_index, sifter_rule) in docket_rules.iter().enumerate() {
            let sifter_ordinal = SifterOrdinal(sifter_rule_index);
            match sifter_rule {
                None => {}
                Some(SifterRule::SifterRuleRemainder) => {
                    sifter_remainder = sifter_remainder.or(Some(sifter_ordinal));
                }
                Some(SifterRule::SifterRulePattern(sifter_pattern)) => {
                    if sifter_pattern.sifter_pattern_content.is_empty() {
                        continue;
                    }
                    match scrutineer_pattern_build(&sifter_pattern.sifter_pattern_content) {
                        Ok(scrutineer_machine) => {
                            let sifter_subject = match sifter_pattern.sifter_pattern_scope {
                                SifterScope::SifterScopeFilename => sifter_filename,
                                SifterScope::SifterScopeStem => sifter_name_stem,
                            };
                            if scrutineer_machine
                                .is_match(&mut scrutineer_machine.create_cache(), sifter_subject)
                            {
                                return SifterAnswer {
                                    sifter_answer_route: Some(sifter_ordinal),
                                    sifter_answer_fault: sifter_faults,
                                };
                            }
                        }
                        Err(scrutineer_fault) => sifter_faults.push(SifterFault {
                            sifter_fault_ordinal: sifter_ordinal,
                            sifter_fault_message: scrutineer_fault,
                        }),
                    }
                }
                Some(SifterRule::SifterRuleFilename(sifter_filename_rule)) => {
                    if docket_filename_match(
                        sifter_filename_rule,
                        sifter_filename,
                        &mut sifter_folded_filename,
                    ) {
                        return SifterAnswer {
                            sifter_answer_route: Some(sifter_ordinal),
                            sifter_answer_fault: sifter_faults,
                        };
                    }
                }
            }
        }

        SifterAnswer {
            sifter_answer_route: sifter_remainder,
            sifter_answer_fault: sifter_faults,
        }
    }
}

fn docket_filename_match(
    sifter_filename_rule: &SifterFilename,
    sifter_filename: &str,
    sifter_folded_filename: &mut Option<String>,
) -> bool {
    let sifter_filename_parts = [
        (
            SifterTest::SifterTestContainment,
            &sifter_filename_rule.sifter_filename_containment,
        ),
        (
            SifterTest::SifterTestPrefix,
            &sifter_filename_rule.sifter_filename_prefix,
        ),
        (
            SifterTest::SifterTestEnd,
            &sifter_filename_rule.sifter_filename_end,
        ),
        (
            SifterTest::SifterTestExtension,
            &sifter_filename_rule.sifter_filename_extension,
        ),
    ];
    let mut sifter_held_flag: Option<bool> = None;
    for (sifter_test, sifter_condition) in sifter_filename_parts {
        if sifter_condition.sifter_condition_content.is_empty() {
            continue;
        }
        let sifter_next_flag = docket_condition_match(
            sifter_test,
            sifter_condition,
            sifter_filename,
            sifter_folded_filename,
        );
        sifter_held_flag = Some(match sifter_held_flag {
            None => sifter_next_flag,
            Some(sifter_prior_flag) => match sifter_condition.sifter_condition_join {
                SifterJoin::SifterJoinConjunction => sifter_prior_flag && sifter_next_flag,
                SifterJoin::SifterJoinDisjunction => sifter_prior_flag || sifter_next_flag,
            },
        });
    }
    sifter_held_flag.unwrap_or(false)
}

fn docket_condition_match(
    sifter_test: SifterTest,
    sifter_condition: &SifterCondition,
    sifter_filename: &str,
    sifter_folded_filename: &mut Option<String>,
) -> bool {
    let sifter_content = sifter_condition.sifter_condition_content.as_str();
    let sifter_extension = if matches!(sifter_test, SifterTest::SifterTestExtension) {
        let sifter_suffix = sifter_content.trim_start_matches('.');
        if sifter_suffix.is_empty() {
            return !sifter_filename.contains('.') || sifter_filename.ends_with('.');
        }
        sifter_suffix
    } else {
        sifter_content
    };
    let (sifter_subject, sifter_folded_needle);
    let sifter_needle = match sifter_condition.sifter_condition_case {
        SifterCase::SifterCaseSensitivity => {
            sifter_subject = sifter_filename;
            sifter_extension
        }
        SifterCase::SifterCaseInsensitivity => {
            sifter_subject = sifter_folded_filename
                .get_or_insert_with(|| sifter_filename.to_lowercase())
                .as_str();
            sifter_folded_needle = sifter_extension.to_lowercase();
            sifter_folded_needle.as_str()
        }
    };
    match sifter_test {
        SifterTest::SifterTestContainment => sifter_subject.contains(sifter_needle),
        SifterTest::SifterTestPrefix => sifter_subject.starts_with(sifter_needle),
        SifterTest::SifterTestEnd => sifter_subject.ends_with(sifter_needle),
        SifterTest::SifterTestExtension => sifter_subject
            .strip_suffix(sifter_needle)
            .is_some_and(|sifter_head| sifter_head.ends_with('.')),
    }
}

fn scrutineer_pattern_build(scrutineer_pattern: &str) -> Result<PikeVM, String> {
    let mut sifter_query = String::with_capacity(SIFTER_CASE_FOLD.len() + scrutineer_pattern.len());
    sifter_query.push_str(SIFTER_CASE_FOLD);
    sifter_query.push_str(scrutineer_pattern);
    PikeVM::builder()
        .thompson(
            Config::new()
                .nfa_size_limit(Some(SCRUTINEER_MATCHER_LIMIT))
                .which_captures(WhichCaptures::Implicit),
        )
        .build(&sifter_query)
        .map_err(|scrutineer_error| scrutineer_error.to_string())
}
