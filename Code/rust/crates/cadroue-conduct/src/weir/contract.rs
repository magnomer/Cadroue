use alloc::{string::String, vec::Vec};

use cadroue_workbench::quire::contract::QuireKind;
use cadroue_workbench::weir::contract::WeirRule;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct WeirClauseItem {
    pub weir_value_byte: *const u8,
    pub weir_value_length: usize,
    pub weir_clause_case: u8,
    pub weir_clause_join: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct WeirRuleItem {
    pub weir_rule_id: [u8; 16],
    pub weir_target_presence: u8,
    pub weir_target_tab: [u8; 16],
    pub weir_rule_form: u8,
    pub weir_inclusion: WeirClauseItem,
    pub weir_prefix: WeirClauseItem,
    pub weir_end: WeirClauseItem,
    pub weir_extension: WeirClauseItem,
    pub weir_pattern_byte: *const u8,
    pub weir_pattern_length: usize,
    pub weir_whole_filename: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct WeirTargetItem {
    pub weir_target_id: [u8; 16],
    pub weir_target_kind: u8,
    pub weir_ordinal_presence: u8,
    pub weir_ordinal: u32,
    pub weir_name_presence: u8,
    pub weir_name_byte: *const u8,
    pub weir_name_length: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct WeirViewItem {
    pub weir_selection_presence: u8,
    pub weir_selection_id: [u8; 16],
    pub weir_rule_pointer: *const WeirRuleItem,
    pub weir_rule_count: usize,
    pub weir_target_pointer: *const WeirTargetItem,
    pub weir_target_count: usize,
}

pub type WeirViewSink = unsafe extern "system" fn(isize, *const WeirViewItem);

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct WeirRunItem {
    pub weir_run_count: usize,
    pub weir_run_total: usize,
    pub weir_run_remainder: usize,
    pub weir_run_fault: usize,
    pub weir_run_cycle: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WeirTarget {
    pub weir_target_id: [u8; 16],
    pub weir_target_kind: QuireKind,
    pub weir_target_name: Option<String>,
    pub weir_target_ordinal: Option<u32>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WeirView {
    pub weir_view_rule: Vec<WeirRule>,
    pub weir_view_selection: Option<[u8; 16]>,
    pub weir_view_target: Vec<WeirTarget>,
}
