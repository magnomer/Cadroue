use alloc::{collections::BTreeSet, string::String, vec::Vec};

use crate::cantle::contract::{
    CantleGroup, CantleHistory, CantlePiece, CantleRefusal, CantleSnapshot,
};
use crate::cantle::course;

pub(super) fn cantle_moment_find(
    cantle_pieces: &[CantlePiece],
    cantle_moment: u128,
) -> Option<usize> {
    cantle_pieces.iter().position(|cantle_piece| {
        cantle_piece.cantle_piece_origin <= cantle_moment
            && cantle_moment < cantle_piece.cantle_piece_end
    })
}

pub(super) fn cantle_piece_find(
    cantle_pieces: &[CantlePiece],
    cantle_piece_identifier: u64,
) -> Result<usize, CantleRefusal> {
    cantle_pieces
        .iter()
        .position(|cantle_piece| cantle_piece.cantle_piece_identifier == cantle_piece_identifier)
        .ok_or(CantleRefusal::CantleRefusalUnfamiliarity)
}

pub(super) fn cantle_piece_remove(
    cantle: &mut CantleHistory,
    cantle_piece_identifiers: &[u64],
) -> Result<CantleSnapshot, CantleRefusal> {
    course::cantle_draft_update(cantle, |cantle_pieces| {
        if cantle_piece_identifiers.is_empty() {
            return Err(CantleRefusal::CantleRefusalRejection);
        }
        for cantle_piece_identifier in cantle_piece_identifiers {
            let cantle_piece_index = cantle_piece_find(cantle_pieces, *cantle_piece_identifier)?;
            cantle_pieces.remove(cantle_piece_index);
        }
        Ok(())
    })
}

pub(super) fn cantle_piece_clear(
    cantle: &mut CantleHistory,
) -> Result<CantleSnapshot, CantleRefusal> {
    course::cantle_draft_update(cantle, |cantle_pieces| {
        cantle_pieces.clear();
        Ok(())
    })
}

fn cantle_piece_move(
    cantle: &mut CantleHistory,
    cantle_piece_identifier: u64,
    cantle_piece_slot: usize,
) -> Result<CantleSnapshot, CantleRefusal> {
    course::cantle_draft_update(cantle, |cantle_pieces| {
        let cantle_piece_index = cantle_piece_find(cantle_pieces, cantle_piece_identifier)?;
        if cantle_piece_slot >= cantle_pieces.len() {
            return Err(CantleRefusal::CantleRefusalRejection);
        }
        if cantle_piece_slot != cantle_piece_index {
            let cantle_piece = cantle_pieces.remove(cantle_piece_index);
            cantle_pieces.insert(cantle_piece_slot, cantle_piece);
        }
        Ok(())
    })
}

fn cantle_group_read(
    cantle_order: &[u64],
    cantle_group: &CantleGroup<'_>,
) -> Result<(BTreeSet<u64>, Option<u64>), CantleRefusal> {
    let cantle_identifiers: BTreeSet<_> = cantle_order.iter().copied().collect();
    let cantle_selection: BTreeSet<_> = cantle_group.cantle_selection.iter().copied().collect();
    let cantle_expectation: BTreeSet<_> = cantle_group.cantle_order.iter().copied().collect();
    if cantle_identifiers.len() != cantle_order.len()
        || cantle_expectation.len() != cantle_group.cantle_order.len()
        || cantle_selection.len() != cantle_group.cantle_selection.len()
        || cantle_selection.is_empty()
    {
        return Err(CantleRefusal::CantleRefusalRejection);
    }
    if cantle_order != cantle_group.cantle_order {
        return Err(CantleRefusal::CantleRefusalStaleness);
    }
    if !cantle_selection.is_subset(&cantle_identifiers) {
        return Err(CantleRefusal::CantleRefusalUnfamiliarity);
    }
    let cantle_anchor = cantle_order
        .iter()
        .position(|cantle_identity| *cantle_identity == cantle_group.cantle_anchor)
        .ok_or(CantleRefusal::CantleRefusalUnfamiliarity)?;
    let cantle_target = cantle_order
        .iter()
        .position(|cantle_identity| *cantle_identity == cantle_group.cantle_target)
        .ok_or(CantleRefusal::CantleRefusalUnfamiliarity)?;
    let cantle_limit = cantle_target + usize::from(cantle_target > cantle_anchor);
    let cantle_predecessor = cantle_order
        .iter()
        .take(cantle_limit)
        .rev()
        .find(|cantle_identity| !cantle_selection.contains(cantle_identity))
        .copied();
    Ok((cantle_selection, cantle_predecessor))
}

pub(super) fn cantle_group_move(
    cantle: &mut CantleHistory,
    cantle_group: CantleGroup<'_>,
) -> Result<(usize, Option<CantleRefusal>), CantleRefusal> {
    let mut cantle_order: Vec<_> = course::cantle_pieces_read(cantle)?
        .iter()
        .map(|cantle_piece| cantle_piece.cantle_piece_identifier)
        .collect();
    let (cantle_selection, mut cantle_predecessor) =
        cantle_group_read(&cantle_order, &cantle_group)?;
    let mut cantle_count = 0;
    for cantle_identity in cantle_group
        .cantle_order
        .iter()
        .filter(|cantle_identity| cantle_selection.contains(cantle_identity))
    {
        let cantle_index = cantle_order
            .iter()
            .position(|cantle_item| cantle_item == cantle_identity)
            .ok_or(CantleRefusal::CantleRefusalUnfamiliarity)?;
        let cantle_slot = cantle_predecessor
            .and_then(|cantle_item| {
                cantle_order
                    .iter()
                    .position(|cantle_entry| *cantle_entry == cantle_item)
            })
            .map_or(0, |cantle_slot| {
                cantle_slot + usize::from(cantle_index > cantle_slot)
            });
        if cantle_slot != cantle_index {
            if let Err(cantle_refusal) = cantle_piece_move(cantle, *cantle_identity, cantle_slot) {
                return Ok((cantle_count, Some(cantle_refusal)));
            }
            cantle_order.remove(cantle_index);
            cantle_order.insert(cantle_slot, *cantle_identity);
            cantle_count += 1;
        }
        cantle_predecessor = Some(*cantle_identity);
    }
    Ok((cantle_count, None))
}

fn cantle_piece_change(
    cantle: &mut CantleHistory,
    cantle_piece_identifier: u64,
    cantle_edit: impl FnOnce(&mut CantlePiece),
) -> Result<CantleSnapshot, CantleRefusal> {
    course::cantle_draft_update(cantle, |cantle_pieces| {
        let cantle_piece_index = cantle_piece_find(cantle_pieces, cantle_piece_identifier)?;
        let Some(cantle_piece) = cantle_pieces.get_mut(cantle_piece_index) else {
            return Err(CantleRefusal::CantleRefusalUnfamiliarity);
        };
        cantle_edit(cantle_piece);
        cantle_piece.cantle_piece_detection = false;
        Ok(())
    })
}

pub(super) fn cantle_piece_sort(
    cantle: &mut CantleHistory,
) -> Result<CantleSnapshot, CantleRefusal> {
    course::cantle_draft_update(cantle, |cantle_pieces| {
        cantle_pieces.sort_by_key(|cantle_piece| {
            (
                cantle_piece.cantle_piece_origin,
                cantle_piece.cantle_piece_end,
            )
        });
        Ok(())
    })
}

pub(super) fn cantle_piece_update(
    cantle: &mut CantleHistory,
    cantle_piece_identifier: u64,
    cantle_piece_name: String,
    cantle_piece_prefix: String,
    cantle_piece_suffix: String,
) -> Result<CantleSnapshot, CantleRefusal> {
    cantle_piece_change(cantle, cantle_piece_identifier, |cantle_piece| {
        cantle_piece.cantle_piece_name = cantle_piece_name;
        cantle_piece.cantle_piece_prefix = cantle_piece_prefix;
        cantle_piece.cantle_piece_suffix = cantle_piece_suffix;
    })
}

pub(super) fn cantle_piece_show(
    cantle: &mut CantleHistory,
    cantle_piece_identifier: u64,
    cantle_piece_hiding: bool,
) -> Result<CantleSnapshot, CantleRefusal> {
    cantle_piece_change(cantle, cantle_piece_identifier, |cantle_piece| {
        cantle_piece.cantle_piece_concealment = cantle_piece_hiding;
    })
}
