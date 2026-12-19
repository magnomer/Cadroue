use alloc::{string::String, vec::Vec};

use crate::cantle::contract::{CANTLE_PALETTE_COUNT, CantlePiece, CantleRefusal};

const CANTLE_PIECE_CEILING: usize = 5000;
const CANTLE_DURATION_MAXIMUM: u128 = (u64::MAX as u128) * 1_000_000_000 + 999_999_999;

pub(super) struct CantleAnswer {
    pub(super) cantle_answer_pieces: Vec<CantlePiece>,
    pub(super) cantle_answer_index: Option<usize>,
}

pub(super) fn cantle_plan_check(
    cantle_pieces: &[CantlePiece],
    cantle_duration: u128,
    cantle_overlap_permission: bool,
) -> Result<(), CantleRefusal> {
    if cantle_pieces.len() > CANTLE_PIECE_CEILING {
        return Err(CantleRefusal::CantleRefusalCeiling);
    }
    if cantle_pieces
        .iter()
        .any(|cantle_piece| cantle_piece.cantle_piece_origin >= cantle_piece.cantle_piece_end)
    {
        return Err(CantleRefusal::CantleRefusalOrder);
    }
    if cantle_duration > CANTLE_DURATION_MAXIMUM
        || cantle_pieces
            .iter()
            .any(|cantle_piece| cantle_piece.cantle_piece_end > cantle_duration)
    {
        return Err(CantleRefusal::CantleRefusalDuration);
    }
    if cantle_overlap_permission {
        return Ok(());
    }
    let mut cantle_ordered_ranges: Vec<(u128, u128)> = cantle_pieces
        .iter()
        .map(|cantle_piece| {
            (
                cantle_piece.cantle_piece_origin,
                cantle_piece.cantle_piece_end,
            )
        })
        .collect();
    cantle_ordered_ranges.sort_unstable_by_key(|(cantle_origin, _)| *cantle_origin);
    let mut cantle_greatest_end: Option<u128> = None;
    for (cantle_origin, cantle_end) in cantle_ordered_ranges {
        if cantle_greatest_end.is_some_and(|cantle_limit| cantle_origin < cantle_limit) {
            return Err(CantleRefusal::CantleRefusalOverlap);
        }
        cantle_greatest_end = Some(
            cantle_greatest_end.map_or(cantle_end, |cantle_limit| cantle_limit.max(cantle_end)),
        );
    }
    Ok(())
}

pub(super) fn cantle_color_resolve(cantle_pieces: &[CantlePiece]) -> u32 {
    cantle_pieces.last().map_or(0, |cantle_piece| {
        cantle_piece
            .cantle_piece_color
            .wrapping_add(1)
            .checked_rem(CANTLE_PALETTE_COUNT)
            .unwrap_or(0)
    })
}

pub(super) fn cantle_color_normalize(cantle_color: u32) -> u32 {
    cantle_color.checked_rem(CANTLE_PALETTE_COUNT).unwrap_or(0)
}

pub(super) fn cantle_piece_add(
    cantle_pieces: &[CantlePiece],
    cantle_cursor: u128,
    cantle_duration: u128,
    cantle_color: u32,
    cantle_overlap_permission: bool,
) -> Result<CantleAnswer, CantleRefusal> {
    if cantle_cursor > CANTLE_DURATION_MAXIMUM || cantle_duration > CANTLE_DURATION_MAXIMUM {
        return Err(CantleRefusal::CantleRefusalDuration);
    }
    cantle_bounds_check(cantle_pieces)?;
    if cantle_cursor >= cantle_duration {
        return Err(CantleRefusal::CantleRefusalMoment);
    }
    let cantle_end = cantle_limit_read(
        cantle_pieces,
        cantle_cursor,
        cantle_duration,
        cantle_overlap_permission,
    );
    cantle_piece_append(
        cantle_pieces,
        cantle_cursor,
        cantle_end,
        cantle_color,
        cantle_overlap_permission,
    )
}

pub(super) fn cantle_edge_set(
    cantle_pieces: &[CantlePiece],
    cantle_active_index: Option<usize>,
    cantle_cursor: u128,
    cantle_duration: Option<u128>,
    cantle_color: u32,
    cantle_overlap_permission: bool,
) -> Result<CantleAnswer, CantleRefusal> {
    let cantle_piece = match cantle_active_index {
        Some(cantle_piece_index) => Some((
            cantle_piece_index,
            cantle_pieces
                .get(cantle_piece_index)
                .ok_or(CantleRefusal::CantleRefusalUnfamiliarity)?,
        )),
        None => None,
    };
    let cantle_addition = match (cantle_piece, cantle_duration) {
        (None, _) => true,
        (Some((_, cantle_item)), Some(_)) => cantle_cursor >= cantle_item.cantle_piece_end,
        (Some((_, cantle_item)), None) => cantle_cursor <= cantle_item.cantle_piece_origin,
    };
    if cantle_addition {
        return match cantle_duration {
            Some(cantle_limit) => cantle_piece_add(
                cantle_pieces,
                cantle_cursor,
                cantle_limit,
                cantle_color,
                cantle_overlap_permission,
            ),
            None => cantle_end_create(
                cantle_pieces,
                cantle_cursor,
                cantle_color,
                cantle_overlap_permission,
            ),
        };
    }
    if cantle_cursor > CANTLE_DURATION_MAXIMUM
        || cantle_duration.is_some_and(|cantle_limit| cantle_limit > CANTLE_DURATION_MAXIMUM)
    {
        return Err(CantleRefusal::CantleRefusalDuration);
    }
    cantle_bounds_check(cantle_pieces)?;
    let Some((cantle_piece_index, cantle_item)) = cantle_piece else {
        return Err(CantleRefusal::CantleRefusalUnfamiliarity);
    };
    let mut cantle_moved_piece = cantle_item.clone();
    if cantle_duration.is_some() {
        cantle_moved_piece.cantle_piece_origin = cantle_cursor;
    } else {
        cantle_moved_piece.cantle_piece_end = cantle_cursor;
    }
    cantle_moved_piece.cantle_piece_detection = false;
    cantle_piece_replace(
        cantle_pieces,
        cantle_piece_index,
        cantle_moved_piece,
        cantle_overlap_permission,
    )
}

pub(super) fn cantle_piece_divide(
    cantle_pieces: &[CantlePiece],
    cantle_active_index: Option<usize>,
    cantle_cursor: u128,
    cantle_color: u32,
) -> Result<CantleAnswer, CantleRefusal> {
    if cantle_cursor > CANTLE_DURATION_MAXIMUM {
        return Err(CantleRefusal::CantleRefusalDuration);
    }
    cantle_bounds_check(cantle_pieces)?;
    let Some(cantle_piece_index) = cantle_active_index else {
        return Err(CantleRefusal::CantleRefusalMoment);
    };
    let Some(cantle_piece) = cantle_pieces.get(cantle_piece_index) else {
        return Err(CantleRefusal::CantleRefusalUnfamiliarity);
    };
    if cantle_cursor <= cantle_piece.cantle_piece_origin
        || cantle_cursor >= cantle_piece.cantle_piece_end
    {
        return Err(CantleRefusal::CantleRefusalMoment);
    }
    if cantle_pieces.len() >= CANTLE_PIECE_CEILING {
        return Err(CantleRefusal::CantleRefusalCeiling);
    }
    let mut cantle_first_piece = cantle_piece.clone();
    cantle_first_piece.cantle_piece_end = cantle_cursor;
    cantle_first_piece.cantle_piece_detection = false;
    let cantle_second_piece =
        cantle_piece_build(cantle_cursor, cantle_piece.cantle_piece_end, cantle_color);
    let mut cantle_divided_pieces = Vec::with_capacity(cantle_pieces.len() + 1);
    cantle_divided_pieces.extend(cantle_pieces.iter().take(cantle_piece_index).cloned());
    cantle_divided_pieces.push(cantle_first_piece);
    cantle_divided_pieces.push(cantle_second_piece);
    cantle_divided_pieces.extend(cantle_pieces.iter().skip(cantle_piece_index + 1).cloned());
    Ok(CantleAnswer {
        cantle_answer_pieces: cantle_divided_pieces,
        cantle_answer_index: Some(cantle_piece_index + 1),
    })
}

fn cantle_end_create(
    cantle_pieces: &[CantlePiece],
    cantle_cursor: u128,
    cantle_color: u32,
    cantle_overlap_permission: bool,
) -> Result<CantleAnswer, CantleRefusal> {
    if cantle_cursor > CANTLE_DURATION_MAXIMUM {
        return Err(CantleRefusal::CantleRefusalDuration);
    }
    cantle_bounds_check(cantle_pieces)?;
    if cantle_cursor == 0 {
        return Err(CantleRefusal::CantleRefusalMoment);
    }
    let cantle_origin =
        cantle_baseline_read(cantle_pieces, cantle_cursor, cantle_overlap_permission);
    cantle_piece_append(
        cantle_pieces,
        cantle_origin,
        cantle_cursor,
        cantle_color,
        cantle_overlap_permission,
    )
}

fn cantle_piece_append(
    cantle_pieces: &[CantlePiece],
    cantle_origin: u128,
    cantle_end: u128,
    cantle_color: u32,
    cantle_overlap_permission: bool,
) -> Result<CantleAnswer, CantleRefusal> {
    if cantle_end <= cantle_origin {
        return Err(CantleRefusal::CantleRefusalOrder);
    }
    if cantle_intersect_check(
        cantle_pieces,
        cantle_origin,
        cantle_end,
        None,
        cantle_overlap_permission,
    ) {
        return Err(CantleRefusal::CantleRefusalOverlap);
    }
    if cantle_pieces.len() >= CANTLE_PIECE_CEILING {
        return Err(CantleRefusal::CantleRefusalCeiling);
    }
    let mut cantle_appended_pieces = Vec::with_capacity(cantle_pieces.len() + 1);
    cantle_appended_pieces.extend_from_slice(cantle_pieces);
    cantle_appended_pieces.push(cantle_piece_build(cantle_origin, cantle_end, cantle_color));
    Ok(CantleAnswer {
        cantle_answer_pieces: cantle_appended_pieces,
        cantle_answer_index: Some(cantle_pieces.len()),
    })
}

fn cantle_piece_replace(
    cantle_pieces: &[CantlePiece],
    cantle_piece_index: usize,
    cantle_piece: CantlePiece,
    cantle_overlap_permission: bool,
) -> Result<CantleAnswer, CantleRefusal> {
    if cantle_piece_index >= cantle_pieces.len() {
        return Err(CantleRefusal::CantleRefusalUnfamiliarity);
    }
    if cantle_intersect_check(
        cantle_pieces,
        cantle_piece.cantle_piece_origin,
        cantle_piece.cantle_piece_end,
        Some(cantle_piece_index),
        cantle_overlap_permission,
    ) {
        return Err(CantleRefusal::CantleRefusalOverlap);
    }
    if cantle_pieces.len() > CANTLE_PIECE_CEILING {
        return Err(CantleRefusal::CantleRefusalCeiling);
    }
    let mut cantle_replaced_pieces = cantle_pieces.to_vec();
    let Some(cantle_slot) = cantle_replaced_pieces.get_mut(cantle_piece_index) else {
        return Err(CantleRefusal::CantleRefusalUnfamiliarity);
    };
    *cantle_slot = cantle_piece;
    Ok(CantleAnswer {
        cantle_answer_pieces: cantle_replaced_pieces,
        cantle_answer_index: Some(cantle_piece_index),
    })
}

fn cantle_piece_build(cantle_origin: u128, cantle_end: u128, cantle_color: u32) -> CantlePiece {
    CantlePiece {
        cantle_piece_identifier: 0,
        cantle_piece_origin: cantle_origin,
        cantle_piece_end: cantle_end,
        cantle_piece_color: cantle_color,
        cantle_piece_name: String::new(),
        cantle_piece_prefix: String::new(),
        cantle_piece_suffix: String::new(),
        cantle_piece_concealment: false,
        cantle_piece_detection: false,
    }
}

fn cantle_bounds_check(cantle_pieces: &[CantlePiece]) -> Result<(), CantleRefusal> {
    if cantle_pieces.iter().any(|cantle_piece| {
        cantle_piece.cantle_piece_origin > CANTLE_DURATION_MAXIMUM
            || cantle_piece.cantle_piece_end > CANTLE_DURATION_MAXIMUM
    }) {
        return Err(CantleRefusal::CantleRefusalDuration);
    }
    Ok(())
}

fn cantle_intersect_check(
    cantle_pieces: &[CantlePiece],
    cantle_origin: u128,
    cantle_end: u128,
    cantle_skip: Option<usize>,
    cantle_overlap_permission: bool,
) -> bool {
    !cantle_overlap_permission
        && cantle_pieces
            .iter()
            .enumerate()
            .any(|(cantle_piece_index, cantle_piece)| {
                cantle_skip != Some(cantle_piece_index)
                    && cantle_origin < cantle_piece.cantle_piece_end
                    && cantle_end > cantle_piece.cantle_piece_origin
            })
}

fn cantle_limit_read(
    cantle_pieces: &[CantlePiece],
    cantle_search_moment: u128,
    cantle_ceiling: u128,
    cantle_overlap_permission: bool,
) -> u128 {
    if cantle_overlap_permission {
        return cantle_ceiling;
    }
    cantle_pieces
        .iter()
        .map(|cantle_piece| cantle_piece.cantle_piece_origin)
        .filter(|cantle_origin| *cantle_origin > cantle_search_moment)
        .min()
        .map_or(cantle_ceiling, |cantle_limit| {
            cantle_limit.min(cantle_ceiling)
        })
}

fn cantle_baseline_read(
    cantle_pieces: &[CantlePiece],
    cantle_limit_moment: u128,
    cantle_overlap_permission: bool,
) -> u128 {
    if cantle_overlap_permission {
        return 0;
    }
    cantle_pieces
        .iter()
        .map(|cantle_piece| cantle_piece.cantle_piece_end)
        .filter(|cantle_end| *cantle_end <= cantle_limit_moment)
        .max()
        .unwrap_or(0)
}
