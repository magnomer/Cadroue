use alloc::vec::Vec;

use super::{PathologistKind, WaybillDossier};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MenderOperation {
    pub mender_operation_kind: PathologistKind,
    pub mender_operation_repair: bool,
    pub mender_operation_persistence: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MenderSalvageMode {
    #[default]
    MenderSalvageReassembly,
    MenderSalvageSeparation,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MenderSalvageBasis {
    #[default]
    MenderSalvageOrigin,
    MenderRepairedBasis,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MenderSalvage {
    pub mender_salvage_activity: bool,
    pub mender_salvage_mode: MenderSalvageMode,
    pub mender_salvage_basis: MenderSalvageBasis,
    pub mender_salvage_persistence: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MenderIntent {
    pub mender_intent_operations: Vec<MenderOperation>,
    pub mender_intent_salvage: MenderSalvage,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MenderSelection {
    pub mender_selection_list: Vec<WaybillDossier>,
    pub mender_selection_slice: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenderSpan {
    pub mender_span_origin: f64,
    pub mender_span_end: f64,
}
