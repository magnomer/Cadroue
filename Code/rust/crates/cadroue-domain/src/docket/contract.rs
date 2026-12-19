use alloc::{string::String, vec::Vec};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SifterRule {
    SifterRuleRemainder,
    SifterRuleFilename(SifterFilename),
    SifterRulePattern(SifterPattern),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SifterFilename {
    pub sifter_filename_containment: SifterCondition,
    pub sifter_filename_prefix: SifterCondition,
    pub sifter_filename_end: SifterCondition,
    pub sifter_filename_extension: SifterCondition,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SifterCondition {
    pub sifter_condition_content: String,
    pub sifter_condition_case: SifterCase,
    pub sifter_condition_join: SifterJoin,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SifterCase {
    SifterCaseSensitivity,
    SifterCaseInsensitivity,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SifterJoin {
    SifterJoinConjunction,
    SifterJoinDisjunction,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SifterPattern {
    pub sifter_pattern_content: String,
    pub sifter_pattern_scope: SifterScope,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SifterScope {
    SifterScopeFilename,
    SifterScopeStem,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct SifterOrdinal(pub usize);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SifterFault {
    pub sifter_fault_ordinal: SifterOrdinal,
    pub sifter_fault_message: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SifterAnswer {
    pub sifter_answer_route: Option<SifterOrdinal>,
    pub sifter_answer_fault: Vec<SifterFault>,
}

pub trait DocketContract {
    fn docket_route_read(docket_rules: &[Option<SifterRule>], docket_name: &str) -> SifterAnswer;
}
