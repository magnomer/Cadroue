use alloc::vec::Vec;

use crate::cantle::contract::{
    CantleDraft, CantleHistory, CantlePiece, CantleRefusal, CantleSnapshot,
};
use crate::cantle::plan;

pub(super) fn cantle_draft_create(
    mut cantle_draft: CantleDraft,
) -> Result<CantleHistory, CantleRefusal> {
    plan::cantle_plan_check(
        &cantle_draft.cantle_draft_pieces,
        cantle_draft.cantle_draft_duration,
        true,
    )?;
    let mut cantle_identifiers = Vec::with_capacity(cantle_draft.cantle_draft_pieces.len());
    let mut cantle_identifier = 1u64;
    for cantle_piece in &mut cantle_draft.cantle_draft_pieces {
        if cantle_piece.cantle_piece_identifier != 0 {
            if cantle_identifiers.contains(&cantle_piece.cantle_piece_identifier) {
                return Err(CantleRefusal::CantleRefusalIdentifier);
            }
            cantle_identifiers.push(cantle_piece.cantle_piece_identifier);
        }
        cantle_piece.cantle_piece_identifier = cantle_identifier_claim(&mut cantle_identifier)?;
    }
    let mut cantle_history = CantleHistory {
        cantle_revision: 0,
        cantle_identifier: 1,
        cantle_current: None,
        cantle_past: Vec::new(),
        cantle_future: Vec::new(),
        cantle_selection: Vec::new(),
        cantle_anchor: None,
    };
    cantle_draft_record(&mut cantle_history, cantle_draft)?;
    Ok(cantle_history)
}

pub(super) fn cantle_draft_read(cantle: &CantleHistory) -> Result<CantleSnapshot, CantleRefusal> {
    cantle_snapshot_build(cantle)
}

pub(super) fn cantle_pieces_read(cantle: &CantleHistory) -> Result<&[CantlePiece], CantleRefusal> {
    let Some(cantle_current) = &cantle.cantle_current else {
        return Err(CantleRefusal::CantleRefusalAbsence);
    };
    Ok(&cantle_current.cantle_draft_pieces)
}

pub(super) fn cantle_piece_import(
    cantle: &mut CantleHistory,
    mut cantle_pieces: Vec<CantlePiece>,
    cantle_overlap_permission: bool,
) -> Result<(CantleSnapshot, Option<u64>), CantleRefusal> {
    let cantle_current = cantle
        .cantle_current
        .as_ref()
        .ok_or(CantleRefusal::CantleRefusalAbsence)?;
    let mut cantle_trail: Vec<CantlePiece> = cantle_current
        .cantle_draft_pieces
        .iter()
        .filter(|cantle_piece| !cantle_piece.cantle_piece_detection)
        .cloned()
        .collect();
    let cantle_duration = cantle_current.cantle_draft_duration;
    let mut cantle_identifier = cantle.cantle_identifier;
    for cantle_piece in &mut cantle_pieces {
        cantle_piece.cantle_piece_identifier = cantle_identifier_claim(&mut cantle_identifier)?;
        cantle_piece.cantle_piece_color =
            plan::cantle_color_normalize(cantle_piece.cantle_piece_color);
    }
    cantle_pieces.append(&mut cantle_trail);
    plan::cantle_plan_check(&cantle_pieces, cantle_duration, cantle_overlap_permission)?;
    let cantle_selection = cantle_pieces
        .first()
        .map(|cantle_piece| cantle_piece.cantle_piece_identifier);
    let cantle_draft = CantleDraft {
        cantle_draft_duration: cantle_duration,
        cantle_draft_pieces: cantle_pieces,
    };
    Ok((cantle_draft_record(cantle, cantle_draft)?, cantle_selection))
}

pub(super) fn cantle_edit_finish(
    cantle: &mut CantleHistory,
    cantle_duration: u128,
    cantle_overlap_permission: bool,
    mut cantle_target: Vec<CantlePiece>,
    cantle_piece_index: Option<usize>,
) -> Result<(CantleSnapshot, Option<u64>), CantleRefusal> {
    plan::cantle_plan_check(&cantle_target, cantle_duration, cantle_overlap_permission)?;
    let cantle_identifiers =
        cantle_identifier_prepare(cantle, cantle_target.len(), cantle_piece_index)?;
    if cantle_identifiers.len() != cantle_target.len() {
        return Err(CantleRefusal::CantleRefusalRejection);
    }
    for (cantle_piece, cantle_identifier) in cantle_target.iter_mut().zip(cantle_identifiers) {
        cantle_piece.cantle_piece_identifier = cantle_identifier;
    }
    let cantle_selection = cantle_piece_index
        .and_then(|cantle_slot| cantle_target.get(cantle_slot))
        .map(|cantle_piece| cantle_piece.cantle_piece_identifier);
    let cantle_snapshot = cantle_draft_record(
        cantle,
        CantleDraft {
            cantle_draft_duration: cantle_duration,
            cantle_draft_pieces: cantle_target,
        },
    )?;
    Ok((cantle_snapshot, cantle_selection))
}

fn cantle_draft_record(
    cantle: &mut CantleHistory,
    cantle_draft: CantleDraft,
) -> Result<CantleSnapshot, CantleRefusal> {
    let cantle_identifier = cantle_identifier_raise(cantle, &cantle_draft)?;
    if cantle.cantle_current.as_ref() != Some(&cantle_draft) {
        let cantle_revision = cantle
            .cantle_revision
            .checked_add(1)
            .ok_or(CantleRefusal::CantleRefusalRevision)?;
        if let Some(cantle_current) = cantle.cantle_current.replace(cantle_draft) {
            cantle.cantle_past.push(cantle_current);
        }
        cantle.cantle_future.clear();
        cantle.cantle_revision = cantle_revision;
    }
    cantle.cantle_identifier = cantle_identifier;
    cantle_snapshot_build(cantle)
}

pub(super) fn cantle_draft_move(
    cantle: &mut CantleHistory,
    cantle_future_flag: bool,
) -> Result<CantleSnapshot, CantleRefusal> {
    if cantle.cantle_current.is_none() {
        return Err(CantleRefusal::CantleRefusalAbsence);
    }
    let (cantle_refusal, cantle_source, cantle_target) = if cantle_future_flag {
        (
            CantleRefusal::CantleRefusalFuture,
            &mut cantle.cantle_future,
            &mut cantle.cantle_past,
        )
    } else {
        (
            CantleRefusal::CantleRefusalPast,
            &mut cantle.cantle_past,
            &mut cantle.cantle_future,
        )
    };
    if cantle_source.is_empty() {
        return Err(cantle_refusal);
    }
    let cantle_revision = cantle
        .cantle_revision
        .checked_add(1)
        .ok_or(CantleRefusal::CantleRefusalRevision)?;
    let Some(cantle_next_draft) = cantle_source.pop() else {
        return Err(cantle_refusal);
    };
    if let Some(cantle_current) = cantle.cantle_current.replace(cantle_next_draft) {
        cantle_target.push(cantle_current);
    }
    cantle.cantle_revision = cantle_revision;
    cantle_snapshot_build(cantle)
}

pub(super) fn cantle_draft_update(
    cantle: &mut CantleHistory,
    cantle_edit: impl FnOnce(&mut Vec<CantlePiece>) -> Result<(), CantleRefusal>,
) -> Result<CantleSnapshot, CantleRefusal> {
    let Some(cantle_current) = &cantle.cantle_current else {
        return Err(CantleRefusal::CantleRefusalAbsence);
    };
    let mut cantle_pieces = cantle_current.cantle_draft_pieces.clone();
    let cantle_duration = cantle_current.cantle_draft_duration;
    cantle_edit(&mut cantle_pieces)?;
    cantle_draft_record(
        cantle,
        CantleDraft {
            cantle_draft_duration: cantle_duration,
            cantle_draft_pieces: cantle_pieces,
        },
    )
}

fn cantle_snapshot_build(cantle: &CantleHistory) -> Result<CantleSnapshot, CantleRefusal> {
    let Some(cantle_current) = &cantle.cantle_current else {
        return Err(CantleRefusal::CantleRefusalAbsence);
    };
    Ok(CantleSnapshot {
        cantle_revision: cantle.cantle_revision,
        cantle_current: cantle_current.clone(),
        cantle_past: !cantle.cantle_past.is_empty(),
        cantle_future: !cantle.cantle_future.is_empty(),
        cantle_selection: cantle.cantle_selection.clone(),
        cantle_anchor: cantle.cantle_anchor,
    })
}

fn cantle_identifier_claim(cantle_identifier: &mut u64) -> Result<u64, CantleRefusal> {
    let cantle_identifier_number = *cantle_identifier;
    *cantle_identifier = cantle_identifier_number
        .checked_add(1)
        .ok_or(CantleRefusal::CantleRefusalIdentifier)?;
    Ok(cantle_identifier_number)
}

fn cantle_identifier_prepare(
    cantle: &CantleHistory,
    cantle_piece_count: usize,
    cantle_piece_index: Option<usize>,
) -> Result<Vec<u64>, CantleRefusal> {
    let Some(cantle_current) = &cantle.cantle_current else {
        return Err(CantleRefusal::CantleRefusalAbsence);
    };
    let cantle_piece_source = cantle_current.cantle_draft_pieces.len();
    let mut cantle_identifiers: Vec<u64> = cantle_current
        .cantle_draft_pieces
        .iter()
        .map(|cantle_piece| cantle_piece.cantle_piece_identifier)
        .collect();
    let cantle_piece_slot = match cantle_piece_count.checked_sub(cantle_piece_source) {
        Some(0) => None,
        Some(1) => Some(cantle_piece_index.ok_or(CantleRefusal::CantleRefusalRejection)?),
        _ => return Err(CantleRefusal::CantleRefusalRejection),
    };
    if let Some(cantle_piece_slot) = cantle_piece_slot {
        if cantle_piece_slot > cantle_piece_source {
            return Err(CantleRefusal::CantleRefusalRejection);
        }
        let mut cantle_identifier = cantle.cantle_identifier;
        let cantle_identifier_number = cantle_identifier_claim(&mut cantle_identifier)?;
        cantle_identifiers.insert(cantle_piece_slot, cantle_identifier_number);
    }
    Ok(cantle_identifiers)
}

fn cantle_identifier_raise(
    cantle: &CantleHistory,
    cantle_draft: &CantleDraft,
) -> Result<u64, CantleRefusal> {
    let mut cantle_identifier = cantle.cantle_identifier;
    let cantle_pieces = cantle
        .cantle_current
        .iter()
        .chain(cantle.cantle_past.iter())
        .chain(cantle.cantle_future.iter())
        .flat_map(|cantle_draft| &cantle_draft.cantle_draft_pieces)
        .chain(&cantle_draft.cantle_draft_pieces);
    for cantle_piece in cantle_pieces {
        if cantle_piece.cantle_piece_identifier >= cantle_identifier {
            cantle_identifier = cantle_piece
                .cantle_piece_identifier
                .checked_add(1)
                .ok_or(CantleRefusal::CantleRefusalIdentifier)?;
        }
    }
    Ok(cantle_identifier)
}
