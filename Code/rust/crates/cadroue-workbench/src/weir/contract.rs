use alloc::{string::String, vec::Vec};
use cadroue_application::{docket::DocketEntrance, mintage::MintageEntrance};

pub use crate::weir::WeirSession;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WeirKind {
    WeirKindInclusion,
    WeirKindPrefix,
    WeirKindEnd,
    WeirKindExtension,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WeirJoin {
    WeirJoinAbsence,
    WeirJoinConjunction,
    WeirJoinDisjunction,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WeirForm {
    WeirFormFilename,
    WeirFormPattern,
    WeirFormRemainder,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WeirReason {
    WeirReasonAbsence,
    WeirReasonUnsuitability,
    WeirUnknownReason,
    WeirReasonMismatch,
    WeirReasonJoin,
    WeirReasonDuplicate,
    WeirUnreachableReason,
    WeirReasonBoundary,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WeirClause {
    pub weir_clause_value: String,
    pub weir_clause_case: bool,
    pub weir_clause_join: WeirJoin,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WeirContent {
    WeirContentFilename {
        weir_filename_inclusion: WeirClause,
        weir_filename_prefix: WeirClause,
        weir_filename_end: WeirClause,
        weir_filename_extension: WeirClause,
    },
    WeirContentPattern {
        weir_pattern_regex: String,
        weir_whole_filename: bool,
    },
    WeirContentRemainder,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WeirRule {
    pub weir_rule_id: [u8; 16],
    pub weir_rule_target: Option<[u8; 16]>,
    pub weir_rule_content: WeirContent,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WeirBoard {
    pub weir_board_rule: Vec<WeirRule>,
    pub weir_board_selection: Option<[u8; 16]>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WeirFault {
    pub weir_fault_pattern: String,
    pub weir_fault_message: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WeirAnswer {
    pub weir_answer_target: Option<[u8; 16]>,
    pub weir_answer_fault: Vec<WeirFault>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WeirDisposition {
    WeirDispositionTarget([u8; 16]),
    WeirDispositionAbsence,
    WeirDispositionCycle,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WeirRouteDecision {
    pub weir_decision_disposition: WeirDisposition,
    pub weir_decision_fault: Vec<WeirFault>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WeirTab {
    pub weir_tab_key: [u8; 16],
    pub weir_tab_automation: bool,
    pub weir_tab_rule: Vec<WeirRule>,
}

pub trait WeirContract {
    fn weir_create(
        &self,
        weir_mintage: MintageEntrance,
        weir_docket: DocketEntrance,
    ) -> WeirSession;

    fn weir_read(&self, weir_session: &WeirSession, weir_tab: [u8; 16]) -> WeirBoard;

    fn weir_add(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        weir_form: WeirForm,
    ) -> Result<[u8; 16], WeirReason>;

    fn weir_remove(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        weir_rule_id: [u8; 16],
    ) -> Result<(), WeirReason>;

    fn weir_select(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        weir_selection: Option<[u8; 16]>,
    ) -> Result<bool, WeirReason>;

    fn weir_move(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        weir_rule_id: [u8; 16],
        weir_index: usize,
    ) -> Result<bool, WeirReason>;

    fn weir_update(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        weir_rule_id: [u8; 16],
        weir_kind: WeirKind,
        weir_value: &str,
    ) -> Result<bool, WeirReason>;

    fn weir_change(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        weir_rule_id: [u8; 16],
        weir_kind: WeirKind,
        weir_case: bool,
    ) -> Result<bool, WeirReason>;

    fn weir_attach(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        weir_rule_id: [u8; 16],
        weir_kind: WeirKind,
        weir_join: WeirJoin,
    ) -> Result<bool, WeirReason>;

    fn weir_parse(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        weir_rule_id: [u8; 16],
        weir_pattern: &str,
    ) -> Result<bool, WeirReason>;

    fn weir_match(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        weir_rule_id: [u8; 16],
        weir_whole_filename: bool,
    ) -> Result<bool, WeirReason>;

    fn weir_send(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        weir_rule_id: [u8; 16],
        weir_target: Option<[u8; 16]>,
    ) -> Result<bool, WeirReason>;

    fn weir_tab_clear(&self, weir_session: &mut WeirSession, weir_tab: [u8; 16]) -> Vec<[u8; 16]>;

    fn weir_rule_read(&self, weir_session: &WeirSession, weir_tab: [u8; 16]) -> Vec<WeirRule>;

    fn weir_rule_replace(
        &self,
        weir_session: &mut WeirSession,
        weir_tab: [u8; 16],
        weir_rules: Vec<WeirRule>,
    ) -> Result<(), WeirReason>;

    fn weir_route_read(&self, weir_session: &WeirSession) -> Vec<([u8; 16], [u8; 16])>;

    fn weir_route_resolve(
        &self,
        weir_session: &WeirSession,
        weir_source: [u8; 16],
        weir_rules: &[WeirRule],
        weir_tabs: &[WeirTab],
        weir_targets: &[[u8; 16]],
        weir_name: &str,
    ) -> WeirRouteDecision;

    fn weir_stage_resolve(
        &self,
        weir_session: &WeirSession,
        weir_rules: &[([u8; 16], WeirContent)],
        weir_targets: &[[u8; 16]],
        weir_name: &str,
    ) -> WeirAnswer;
}
