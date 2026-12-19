use alloc::vec::Vec;
use core::iter::once;

use crate::surveyor::contract::{
    SURVEYOR_PIECE_CEILING, SurveyorBoundary, SurveyorPiece, SurveyorRange, SurveyorRefusal,
};

use super::plan::{surveyor_maximum_check, surveyor_piece_append};

pub(super) fn surveyor_combine_resolve(
    surveyor_existing_pieces: &[SurveyorPiece],
    surveyor_excluded_ranges: &[SurveyorRange],
    surveyor_kept_ranges: &[SurveyorRange],
    surveyor_boundaries: &[SurveyorBoundary],
    surveyor_duration: u128,
) -> Result<Vec<SurveyorPiece>, SurveyorRefusal> {
    surveyor_maximum_check(
        once(surveyor_duration)
            .chain(
                surveyor_excluded_ranges
                    .iter()
                    .chain(surveyor_kept_ranges)
                    .flat_map(|surveyor_range| {
                        [
                            surveyor_range.surveyor_range_origin,
                            surveyor_range.surveyor_range_end,
                        ]
                    }),
            )
            .chain(surveyor_boundaries.iter().flat_map(|surveyor_boundary| {
                [
                    surveyor_boundary.surveyor_boundary_time,
                    surveyor_boundary.surveyor_boundary_minimum,
                ]
            }))
            .chain(surveyor_existing_pieces.iter().flat_map(|surveyor_piece| {
                [
                    surveyor_piece.surveyor_piece_origin,
                    surveyor_piece.surveyor_piece_end,
                ]
            })),
    )?;

    let surveyor_holes = surveyor_combine_normalize(surveyor_excluded_ranges, surveyor_duration);
    let mut surveyor_content_ranges = Vec::with_capacity(surveyor_holes.len() + 1);
    let mut surveyor_content_cursor = 0;
    for surveyor_hole in &surveyor_holes {
        if surveyor_hole.surveyor_range_origin > surveyor_content_cursor {
            surveyor_content_ranges.push(SurveyorRange {
                surveyor_range_origin: surveyor_content_cursor,
                surveyor_range_end: surveyor_hole.surveyor_range_origin,
            });
        }
        surveyor_content_cursor = surveyor_content_cursor.max(surveyor_hole.surveyor_range_end);
    }
    if surveyor_duration > surveyor_content_cursor {
        surveyor_content_ranges.push(SurveyorRange {
            surveyor_range_origin: surveyor_content_cursor,
            surveyor_range_end: surveyor_duration,
        });
    }

    let mut surveyor_hard_moments = Vec::with_capacity(surveyor_kept_ranges.len() * 2);
    for surveyor_span in surveyor_kept_ranges {
        surveyor_hard_moments.push(surveyor_span.surveyor_range_origin.min(surveyor_duration));
        surveyor_hard_moments.push(surveyor_span.surveyor_range_end.min(surveyor_duration));
    }
    surveyor_hard_moments.sort_unstable();
    surveyor_hard_moments.dedup();

    let mut surveyor_soft_boundaries: Vec<(u128, u128)> = surveyor_boundaries
        .iter()
        .map(|surveyor_boundary| {
            (
                surveyor_boundary
                    .surveyor_boundary_time
                    .min(surveyor_duration),
                surveyor_boundary.surveyor_boundary_minimum,
            )
        })
        .collect();
    surveyor_soft_boundaries.sort_unstable_by_key(|surveyor_soft_entry| surveyor_soft_entry.0);

    let mut surveyor_result = Vec::with_capacity(
        (surveyor_content_ranges.len()
            + surveyor_hard_moments.len()
            + surveyor_soft_boundaries.len()
            + surveyor_existing_pieces.len())
        .min(SURVEYOR_PIECE_CEILING),
    );

    for surveyor_section in &surveyor_content_ranges {
        let surveyor_section_origin = surveyor_section.surveyor_range_origin;
        let surveyor_section_end = surveyor_section.surveyor_range_end;
        let surveyor_hard_origin = surveyor_hard_moments
            .partition_point(|&surveyor_moment| surveyor_moment <= surveyor_section_origin);
        let surveyor_hard_end = surveyor_hard_moments
            .partition_point(|&surveyor_moment| surveyor_moment < surveyor_section_end);

        let mut surveyor_stretch_origin = surveyor_section_origin;
        for surveyor_stretch_end in surveyor_hard_moments
            .get(surveyor_hard_origin..surveyor_hard_end)
            .into_iter()
            .flatten()
            .copied()
            .chain(once(surveyor_section_end))
        {
            let mut surveyor_cursor = surveyor_stretch_origin;
            for &(surveyor_soft_time, surveyor_soft_minimum) in &surveyor_soft_boundaries {
                if surveyor_soft_time <= surveyor_cursor
                    || surveyor_soft_time >= surveyor_stretch_end
                    || surveyor_soft_time - surveyor_cursor < surveyor_soft_minimum
                    || surveyor_stretch_end - surveyor_soft_time < surveyor_soft_minimum
                {
                    continue;
                }
                surveyor_combine_append(&mut surveyor_result, surveyor_cursor, surveyor_soft_time)?;
                surveyor_cursor = surveyor_soft_time;
            }
            surveyor_combine_append(&mut surveyor_result, surveyor_cursor, surveyor_stretch_end)?;
            surveyor_stretch_origin = surveyor_stretch_end;
        }
    }

    for surveyor_piece in surveyor_existing_pieces {
        if !surveyor_piece.surveyor_piece_detection {
            surveyor_piece_append(&mut surveyor_result, *surveyor_piece)?;
        }
    }

    surveyor_result.sort_by_key(|surveyor_piece| {
        (
            surveyor_piece.surveyor_piece_origin,
            surveyor_piece.surveyor_piece_end,
        )
    });

    Ok(surveyor_result)
}

fn surveyor_combine_normalize(
    surveyor_blank_ranges: &[SurveyorRange],
    surveyor_duration: u128,
) -> Vec<SurveyorRange> {
    let mut surveyor_ranges: Vec<SurveyorRange> = surveyor_blank_ranges
        .iter()
        .map(|surveyor_span| SurveyorRange {
            surveyor_range_origin: surveyor_span.surveyor_range_origin.min(surveyor_duration),
            surveyor_range_end: surveyor_span.surveyor_range_end.min(surveyor_duration),
        })
        .filter(|surveyor_span| {
            surveyor_span.surveyor_range_end > surveyor_span.surveyor_range_origin
        })
        .collect();
    surveyor_ranges.sort_unstable_by_key(|surveyor_span| surveyor_span.surveyor_range_origin);

    surveyor_ranges.dedup_by(|surveyor_next_range, surveyor_previous_range| {
        if surveyor_next_range.surveyor_range_origin <= surveyor_previous_range.surveyor_range_end {
            surveyor_previous_range.surveyor_range_end = surveyor_previous_range
                .surveyor_range_end
                .max(surveyor_next_range.surveyor_range_end);
            true
        } else {
            false
        }
    });
    surveyor_ranges
}

fn surveyor_combine_append(
    surveyor_result: &mut Vec<SurveyorPiece>,
    surveyor_origin: u128,
    surveyor_end: u128,
) -> Result<(), SurveyorRefusal> {
    surveyor_piece_append(
        surveyor_result,
        SurveyorPiece {
            surveyor_piece_origin: surveyor_origin,
            surveyor_piece_end: surveyor_end,
            surveyor_piece_concealment: false,
            surveyor_piece_detection: true,
        },
    )
}
