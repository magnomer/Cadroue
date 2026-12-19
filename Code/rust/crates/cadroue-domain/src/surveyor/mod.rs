mod combine;
pub mod contract;
mod fade;
mod finding;
mod plan;

use alloc::vec::Vec;

use crate::surveyor::contract::{
    CalibratorAxis, CalibratorBounds, CalibratorRefusal, SurveyorBoundary, SurveyorContract,
    SurveyorFinding, SurveyorHarvest, SurveyorPiece, SurveyorRange, SurveyorRefusal,
};

pub struct SurveyorEntrance;

impl SurveyorContract for SurveyorEntrance {
    fn surveyor_visibility_check(
        surveyor_origin: u128,
        surveyor_end: u128,
        surveyor_concealment: bool,
    ) -> bool {
        plan::surveyor_visibility_check(surveyor_origin, surveyor_end, surveyor_concealment)
    }

    fn surveyor_combine_resolve(
        surveyor_existing_pieces: &[SurveyorPiece],
        surveyor_excluded_ranges: &[SurveyorRange],
        surveyor_kept_ranges: &[SurveyorRange],
        surveyor_combine_boundaries: &[SurveyorBoundary],
        surveyor_combine_duration: u128,
    ) -> Result<Vec<SurveyorPiece>, SurveyorRefusal> {
        combine::surveyor_combine_resolve(
            surveyor_existing_pieces,
            surveyor_excluded_ranges,
            surveyor_kept_ranges,
            surveyor_combine_boundaries,
            surveyor_combine_duration,
        )
    }

    fn surveyor_finding_resolve(
        surveyor_findings: Vec<SurveyorFinding>,
        surveyor_duration: u128,
    ) -> SurveyorHarvest {
        finding::surveyor_finding_resolve(surveyor_findings, surveyor_duration)
    }

    fn surveyor_bounds_read(calibrator_axis: CalibratorAxis) -> CalibratorBounds {
        plan::calibrator_bounds_read(calibrator_axis)
    }

    fn surveyor_threshold_resolve(surveyor_sensitivity: f64) -> Result<f64, CalibratorRefusal> {
        plan::calibrator_threshold_resolve(surveyor_sensitivity)
    }

    fn surveyor_span_resolve(surveyor_seconds: f64) -> u128 {
        finding::surveyor_span_resolve(surveyor_seconds)
    }
}
