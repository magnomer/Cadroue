use alloc::{string::String, vec::Vec};

pub const CANTLE_PALETTE_COUNT: u32 = 10;

pub struct CantleHistory {
    pub(super) cantle_revision: u64,
    pub(super) cantle_identifier: u64,
    pub(super) cantle_current: Option<CantleDraft>,
    pub(super) cantle_past: Vec<CantleDraft>,
    pub(super) cantle_future: Vec<CantleDraft>,
    pub(super) cantle_selection: Vec<u64>,
    pub(super) cantle_anchor: Option<u64>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CantlePiece {
    pub cantle_piece_identifier: u64,
    pub cantle_piece_origin: u128,
    pub cantle_piece_end: u128,
    pub cantle_piece_color: u32,
    pub cantle_piece_name: String,
    pub cantle_piece_prefix: String,
    pub cantle_piece_suffix: String,
    pub cantle_piece_concealment: bool,
    pub cantle_piece_detection: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CantleDraft {
    pub cantle_draft_duration: u128,
    pub cantle_draft_pieces: Vec<CantlePiece>,
}

#[derive(Clone, Debug)]
pub struct CantleSnapshot {
    pub cantle_revision: u64,
    pub cantle_current: CantleDraft,
    pub cantle_past: bool,
    pub cantle_future: bool,
    pub cantle_selection: Vec<u64>,
    pub cantle_anchor: Option<u64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CantleRefusal {
    CantleRefusalAbsence,
    CantleRefusalUnfamiliarity,
    CantleRefusalClosure,
    CantleRefusalStaleness,
    CantleRefusalRejection,
    CantleRefusalOrder,
    CantleRefusalDuration,
    CantleRefusalOverlap,
    CantleRefusalCeiling,
    CantleRefusalPast,
    CantleRefusalFuture,
    CantleRefusalRevision,
    CantleRefusalIdentifier,
    CantleRefusalMoment,
}

pub enum CantleEdit<'order> {
    CantleEditAddition(u128),
    CantleEditOrigin(u128),
    CantleEditEnd(u128),
    CantleEditDivision(u128),
    CantleEditRemoval(Vec<u64>),
    CantleEditClearance,
    CantleEditGroup(CantleGroup<'order>),
    CantleEditSorting,
    CantleEditNaming(u64, String, String, String),
    CantleEditVisibility(u64, bool),
    CantleEditDetection(Vec<CantlePiece>),
    CantleEditPast,
    CantleEditFuture,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CantleOutcome {
    pub cantle_count: usize,
    pub cantle_refusal: Option<CantleRefusal>,
    pub cantle_selection: Option<u64>,
}

pub trait CantleContract {
    fn cantle_draft_create(
        &self,
        cantle_draft: CantleDraft,
    ) -> Result<CantleHistory, CantleRefusal>;

    fn cantle_draft_read(
        &self,
        cantle_history: &CantleHistory,
    ) -> Result<CantleSnapshot, CantleRefusal>;

    fn cantle_edit_apply(
        &self,
        cantle_history: &mut CantleHistory,
        cantle_edit: CantleEdit<'_>,
        cantle_overlap_permission: bool,
    ) -> Result<CantleOutcome, CantleRefusal>;

    fn cantle_selection_set(
        &self,
        cantle_history: &mut CantleHistory,
        cantle_selection: Vec<u64>,
        cantle_anchor: Option<u64>,
    ) -> Result<bool, CantleRefusal>;
}

pub struct CantleGroup<'order> {
    pub cantle_order: &'order [u64],
    pub cantle_selection: &'order [u64],
    pub cantle_anchor: u64,
    pub cantle_target: u64,
}
