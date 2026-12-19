pub mod contract;

use alloc::vec::Vec;

use cadroue_workbench::milestone::MilestoneEntrance as WorkbenchEntrance;
use cadroue_workbench::milestone::contract::{
    MilestoneContract as _, MilestoneDirection, MilestoneLanding,
};

use crate::conduct::contract::ConductSession;
use crate::conduct::{conduct_number_build, conduct_number_split};
use crate::milestone::contract::{
    MilestoneRangePair, MilestoneReadingSink, MilestoneReadingSnapshot, MilestoneWordPair,
};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn milestone_landing_resolve(
    conduct_session: *mut ConductSession,
    milestone_tab: *const [u8; 16],
    milestone_cursor: *const MilestoneWordPair,
    milestone_direction: u8,
    milestone_target: *mut MilestoneWordPair,
) -> u8 {
    let milestone_cursor = unsafe { &*milestone_cursor };
    let milestone_heading = match milestone_direction {
        0 => MilestoneDirection::MilestonePreviousDirection,
        1 => MilestoneDirection::MilestoneNearestDirection,
        2 => MilestoneDirection::MilestoneNextDirection,
        _ => return 4,
    };
    let Some(milestone_board) = unsafe { &mut *conduct_session }
        .conduct_atelier
        .milestone_session
        .as_mut()
    else {
        return 3;
    };
    let milestone_landing = WorkbenchEntrance.milestone_resolve(
        milestone_board,
        unsafe { *milestone_tab },
        conduct_number_build(
            milestone_cursor.milestone_low_word,
            milestone_cursor.milestone_high_word,
        ),
        milestone_heading,
    );
    match milestone_landing {
        MilestoneLanding::MilestoneLandingMoment(milestone_moment) => {
            unsafe {
                *milestone_target = milestone_word_build(milestone_moment);
            }
            1
        }
        MilestoneLanding::MilestoneLandingSuspension => 2,
        MilestoneLanding::MilestoneLandingAbsence => 3,
        MilestoneLanding::MilestoneLandingFailure => 4,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn milestone_bounds_read(
    conduct_session: *const ConductSession,
    milestone_tab: *const [u8; 16],
    milestone_origin: *const MilestoneWordPair,
    milestone_limit: *const MilestoneWordPair,
    milestone_entirety: u8,
    conduct_context: isize,
    milestone_sink: MilestoneReadingSink,
) {
    let milestone_origin = unsafe { &*milestone_origin };
    let milestone_limit = unsafe { &*milestone_limit };
    let milestone_reading = unsafe { &*conduct_session }
        .conduct_atelier
        .milestone_session
        .as_ref()
        .and_then(|milestone_board| {
            WorkbenchEntrance.milestone_bounds_read(
                milestone_board,
                unsafe { *milestone_tab },
                (
                    conduct_number_build(
                        milestone_origin.milestone_low_word,
                        milestone_origin.milestone_high_word,
                    ),
                    conduct_number_build(
                        milestone_limit.milestone_low_word,
                        milestone_limit.milestone_high_word,
                    ),
                ),
                milestone_entirety != 0,
            )
        });
    let Some(milestone_reading) = milestone_reading else {
        let milestone_snapshot = MilestoneReadingSnapshot {
            milestone_anchors: [].as_ptr(),
            milestone_anchors_length: 0,
            milestone_coverage: [].as_ptr(),
            milestone_coverage_length: 0,
        };
        unsafe { milestone_sink(conduct_context, &milestone_snapshot) };
        return;
    };
    let milestone_anchors: Vec<MilestoneWordPair> = milestone_reading
        .milestone_reading_anchors
        .into_iter()
        .map(milestone_word_build)
        .collect();
    let milestone_coverage: Vec<MilestoneRangePair> = milestone_reading
        .milestone_reading_coverage
        .into_iter()
        .map(|milestone_range| {
            let milestone_origin_word =
                milestone_word_build(milestone_range.milestone_range_origin);
            let milestone_limit_word = milestone_word_build(milestone_range.milestone_range_limit);
            MilestoneRangePair {
                milestone_origin_tail: milestone_origin_word.milestone_low_word,
                milestone_origin_head: milestone_origin_word.milestone_high_word,
                milestone_limit_tail: milestone_limit_word.milestone_low_word,
                milestone_limit_head: milestone_limit_word.milestone_high_word,
            }
        })
        .collect();
    let milestone_snapshot = MilestoneReadingSnapshot {
        milestone_anchors: milestone_anchors.as_ptr(),
        milestone_anchors_length: milestone_anchors.len(),
        milestone_coverage: milestone_coverage.as_ptr(),
        milestone_coverage_length: milestone_coverage.len(),
    };
    unsafe { milestone_sink(conduct_context, &milestone_snapshot) };
}

const fn milestone_word_build(milestone_value: u128) -> MilestoneWordPair {
    let (milestone_low_word, milestone_high_word) = conduct_number_split(milestone_value);
    MilestoneWordPair {
        milestone_low_word,
        milestone_high_word,
    }
}
