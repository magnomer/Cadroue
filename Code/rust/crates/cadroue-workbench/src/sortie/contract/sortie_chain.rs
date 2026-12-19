use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

use super::SortieTarget;
use crate::formulary::contract::FormularyEntry;
use crate::weir::contract::WeirContent;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SortieRelayItem {
    pub sortie_relay_work: [u8; 16],
    pub sortie_relay_batch: [u8; 16],
    pub sortie_relay_tab: [u8; 16],
    pub sortie_relay_target: [u8; 16],
    pub sortie_relay_pid: i32,
    pub sortie_relay_stamp: i64,
    pub sortie_relay_absence: bool,
    pub sortie_relay_source: Vec<String>,
    pub sortie_relay_output: String,
    pub sortie_relay_existence: bool,
    pub sortie_relay_completion: bool,
    pub sortie_relay_ending: bool,
    pub sortie_relay_combination: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SortieChainKind {
    SortieChainDivision,
    SortieChainEdit,
    SortieChainFix,
    SortieChainAudio,
    SortieChainConversion,
    SortieChainCombination,
    SortieChainChannel,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SortieChainNaming {
    #[default]
    SortieChainBase,
    SortieChainStem,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SortieChainInput {
    pub sortie_input_path: String,
    pub sortie_input_stage: [u8; 16],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SortieChainRule {
    pub sortie_rule_target: [u8; 16],
    pub sortie_rule_content: WeirContent,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SortieChainStage {
    pub sortie_stage_key: [u8; 16],
    pub sortie_stage_tab: [u8; 16],
    pub sortie_stage_kind: SortieChainKind,
    pub sortie_stage_title: String,
    pub sortie_stage_automation: bool,
    pub sortie_stage_selection: Option<FormularyEntry>,
    pub sortie_stage_grouping: bool,
    pub sortie_stage_strictness: bool,
    pub sortie_stage_naming: SortieChainNaming,
    pub sortie_stage_target: [u8; 16],
    pub sortie_stage_branch: Vec<[u8; 16]>,
    pub sortie_stage_rule: Vec<SortieChainRule>,
    pub sortie_stage_input: Vec<SortieChainInput>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SortieChain {
    pub sortie_chain_batch: [u8; 16],
    pub sortie_chain_entry: [u8; 16],
    pub sortie_chain_time: i64,
    pub sortie_chain_stage: Vec<SortieChainStage>,
    pub sortie_chain_receipt: BTreeSet<[u8; 16]>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SortieStageResult {
    pub sortie_stage_count: usize,
    pub sortie_stage_path: Vec<String>,
    pub sortie_stage_wording: Vec<String>,
}

pub type SortieRelayRoutes = BTreeMap<[u8; 16], (SortieTarget, [u8; 16])>;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SortieRelayOrder {
    pub sortie_relay_batch: [u8; 16],
    pub sortie_relay_source: [u8; 16],
    pub sortie_relay_target: SortieTarget,
    pub sortie_relay_routes: SortieRelayRoutes,
}
