pub mod contract;
mod course;
mod list;
mod plan;

use alloc::{vec, vec::Vec};

use crate::cantle::contract::{
    CantleContract, CantleDraft, CantleEdit, CantleHistory, CantleOutcome, CantlePiece,
    CantleRefusal, CantleSnapshot,
};

pub struct CantleEntrance;

impl CantleContract for CantleEntrance {
    fn cantle_draft_create(
        &self,
        cantle_draft: CantleDraft,
    ) -> Result<CantleHistory, CantleRefusal> {
        course::cantle_draft_create(cantle_draft)
    }

    fn cantle_draft_read(
        &self,
        cantle_history: &CantleHistory,
    ) -> Result<CantleSnapshot, CantleRefusal> {
        course::cantle_draft_read(cantle_history)
    }

    fn cantle_edit_apply(
        &self,
        cantle_history: &mut CantleHistory,
        cantle_edit: CantleEdit<'_>,
        cantle_overlap_permission: bool,
    ) -> Result<CantleOutcome, CantleRefusal> {
        let _ = course::cantle_draft_read(cantle_history)?;
        let cantle_target = cantle_history.cantle_anchor.or_else(|| {
            (cantle_history.cantle_selection.len() == 1)
                .then(|| cantle_history.cantle_selection.first().copied())
                .flatten()
        });
        let mut cantle_count = 0;
        let mut cantle_refusal = None;
        let mut cantle_selection = None;
        let cantle_snapshot = match cantle_edit {
            CantleEdit::CantleEditAddition(cantle_cursor)
            | CantleEdit::CantleEditOrigin(cantle_cursor)
            | CantleEdit::CantleEditEnd(cantle_cursor)
            | CantleEdit::CantleEditDivision(cantle_cursor) => {
                let cantle_spec = match cantle_edit {
                    CantleEdit::CantleEditAddition(_) => {
                        (None, cantle_cursor, cantle_overlap_permission, 0)
                    }
                    CantleEdit::CantleEditOrigin(_) => {
                        (cantle_target, cantle_cursor, cantle_overlap_permission, 1)
                    }
                    CantleEdit::CantleEditEnd(_) => {
                        (cantle_target, cantle_cursor, cantle_overlap_permission, 2)
                    }
                    _ => (cantle_target, cantle_cursor, true, 3),
                };
                let (cantle_result, cantle_lead) = cantle_survey_run(cantle_history, cantle_spec)?;
                cantle_selection = cantle_lead;
                cantle_result
            }
            CantleEdit::CantleEditRemoval(cantle_identifiers) => {
                list::cantle_piece_remove(cantle_history, &cantle_identifiers)?
            }
            CantleEdit::CantleEditClearance => list::cantle_piece_clear(cantle_history)?,
            CantleEdit::CantleEditGroup(cantle_group) => {
                let (cantle_amount, cantle_shortfall) =
                    list::cantle_group_move(cantle_history, cantle_group)?;
                cantle_count = cantle_amount;
                cantle_refusal = cantle_shortfall;
                course::cantle_draft_read(cantle_history)?
            }
            CantleEdit::CantleEditSorting => list::cantle_piece_sort(cantle_history)?,
            CantleEdit::CantleEditNaming(
                cantle_identifier,
                cantle_name,
                cantle_prefix,
                cantle_suffix,
            ) => list::cantle_piece_update(
                cantle_history,
                cantle_identifier,
                cantle_name,
                cantle_prefix,
                cantle_suffix,
            )?,
            CantleEdit::CantleEditVisibility(cantle_identifier, cantle_concealment) => {
                list::cantle_piece_show(cantle_history, cantle_identifier, cantle_concealment)?
            }
            CantleEdit::CantleEditDetection(cantle_pieces) => {
                let (cantle_result, cantle_lead) = course::cantle_piece_import(
                    cantle_history,
                    cantle_pieces,
                    cantle_overlap_permission,
                )?;
                cantle_selection = cantle_lead;
                cantle_result
            }
            CantleEdit::CantleEditPast => course::cantle_draft_move(cantle_history, false)?,
            CantleEdit::CantleEditFuture => course::cantle_draft_move(cantle_history, true)?,
        };
        cantle_selection_sync(
            cantle_history,
            &cantle_snapshot.cantle_current.cantle_draft_pieces,
            cantle_selection,
        );
        Ok(CantleOutcome {
            cantle_count,
            cantle_refusal,
            cantle_selection,
        })
    }

    fn cantle_selection_set(
        &self,
        cantle_history: &mut CantleHistory,
        cantle_selection: Vec<u64>,
        cantle_anchor: Option<u64>,
    ) -> Result<bool, CantleRefusal> {
        let cantle_pieces = course::cantle_pieces_read(cantle_history)?;
        let mut cantle_entries = Vec::with_capacity(cantle_selection.len());
        for cantle_id in cantle_selection {
            if cantle_pieces
                .iter()
                .any(|cantle_piece| cantle_piece.cantle_piece_identifier == cantle_id)
                && !cantle_entries.contains(&cantle_id)
            {
                cantle_entries.push(cantle_id);
            }
        }
        let cantle_resolved_anchor = cantle_anchor
            .filter(|cantle_id| {
                cantle_pieces
                    .iter()
                    .any(|cantle_piece| cantle_piece.cantle_piece_identifier == *cantle_id)
            })
            .or_else(|| cantle_entries.first().copied());
        if cantle_history.cantle_selection == cantle_entries
            && cantle_history.cantle_anchor == cantle_resolved_anchor
        {
            return Ok(false);
        }
        cantle_history.cantle_selection = cantle_entries;
        cantle_history.cantle_anchor = cantle_resolved_anchor;
        Ok(true)
    }
}

fn cantle_selection_sync(
    cantle_history: &mut CantleHistory,
    cantle_pieces: &[CantlePiece],
    cantle_selection: Option<u64>,
) {
    if let Some(cantle_lead) = cantle_selection {
        cantle_history.cantle_selection = vec![cantle_lead];
        cantle_history.cantle_anchor = Some(cantle_lead);
        return;
    }
    cantle_history.cantle_selection.retain(|cantle_id| {
        cantle_pieces
            .iter()
            .any(|cantle_piece| cantle_piece.cantle_piece_identifier == *cantle_id)
    });
    if cantle_history.cantle_anchor.is_some_and(|cantle_anchor| {
        !cantle_pieces
            .iter()
            .any(|cantle_piece| cantle_piece.cantle_piece_identifier == cantle_anchor)
    }) {
        cantle_history.cantle_anchor = cantle_history.cantle_selection.first().copied();
    }
}

fn cantle_survey_run(
    cantle_history: &mut CantleHistory,
    (cantle_selection, cantle_cursor, cantle_overlap, cantle_mode): (Option<u64>, u128, bool, u8),
) -> Result<(CantleSnapshot, Option<u64>), CantleRefusal> {
    let cantle_current = cantle_history
        .cantle_current
        .as_ref()
        .ok_or(CantleRefusal::CantleRefusalAbsence)?;
    let cantle_duration = cantle_current.cantle_draft_duration;
    let cantle_pieces = &cantle_current.cantle_draft_pieces;
    let cantle_target = cantle_selection
        .and_then(|cantle_id| list::cantle_piece_find(cantle_pieces, cantle_id).ok())
        .or_else(|| list::cantle_moment_find(cantle_pieces, cantle_cursor));
    let cantle_color = plan::cantle_color_resolve(cantle_pieces);
    let cantle_answer = match cantle_mode {
        0 => plan::cantle_piece_add(
            cantle_pieces,
            cantle_cursor,
            cantle_duration,
            cantle_color,
            cantle_overlap,
        )?,
        1 | 2 => plan::cantle_edge_set(
            cantle_pieces,
            cantle_target,
            cantle_cursor,
            (cantle_mode == 1).then_some(cantle_duration),
            cantle_color,
            cantle_overlap,
        )?,
        _ => plan::cantle_piece_divide(cantle_pieces, cantle_target, cantle_cursor, cantle_color)?,
    };
    course::cantle_edit_finish(
        cantle_history,
        cantle_duration,
        cantle_overlap,
        cantle_answer.cantle_answer_pieces,
        cantle_answer.cantle_answer_index,
    )
}
