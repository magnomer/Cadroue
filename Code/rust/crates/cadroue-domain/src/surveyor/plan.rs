use alloc::vec::Vec;

use crate::notary::contract::NOTARY_NANOSECOND_SCALE;
use crate::surveyor::contract::{
    CalibratorAxis, CalibratorBounds, CalibratorRefusal, SURVEYOR_PIECE_CEILING, SurveyorPiece,
    SurveyorRefusal,
};

const SURVEYOR_DURATION_MAXIMUM: u128 = (u64::MAX as u128) * (NOTARY_NANOSECOND_SCALE as u128)
    + ((NOTARY_NANOSECOND_SCALE as u128) - 1);

pub(super) fn surveyor_maximum_check(
    surveyor_values: impl IntoIterator<Item = u128>,
) -> Result<(), SurveyorRefusal> {
    if surveyor_values
        .into_iter()
        .any(|surveyor_value| surveyor_value > SURVEYOR_DURATION_MAXIMUM)
    {
        return Err(SurveyorRefusal::SurveyorRefusalDuration);
    }
    Ok(())
}

pub(super) fn surveyor_piece_append(
    surveyor_pieces: &mut Vec<SurveyorPiece>,
    surveyor_piece: SurveyorPiece,
) -> Result<(), SurveyorRefusal> {
    if surveyor_pieces.len() == SURVEYOR_PIECE_CEILING {
        return Err(SurveyorRefusal::SurveyorRefusalCeiling);
    }
    surveyor_pieces.push(surveyor_piece);
    Ok(())
}

pub(super) fn surveyor_visibility_check(
    surveyor_origin: u128,
    surveyor_end: u128,
    surveyor_concealment: bool,
) -> bool {
    !surveyor_concealment && surveyor_origin < surveyor_end
}

pub(super) fn calibrator_bounds_read(calibrator_axis: CalibratorAxis) -> CalibratorBounds {
    let (calibrator_bounds_minimum, calibrator_bounds_maximum, calibrator_bounds_default) =
        match calibrator_axis {
            CalibratorAxis::CalibratorSceneSensitivity => (0.0, 100.0, 50.0),
            CalibratorAxis::CalibratorSceneMinimum => (0.0, 30.0, 0.5),
            CalibratorAxis::CalibratorStillnessTolerance => (0.0, 5.0, 0.1),
            CalibratorAxis::CalibratorStillnessMinimum => (0.0, 60.0, 1.0),
            CalibratorAxis::CalibratorLuminanceThreshold => (0.0, 50.0, 8.0),
            CalibratorAxis::CalibratorLuminanceInterval => (0.1, 5.0, 0.5),
            CalibratorAxis::CalibratorLuminanceMinimum => (0.0, 10.0, 0.5),
            CalibratorAxis::CalibratorSilenceThreshold => (-80.0, 0.0, -30.0),
            CalibratorAxis::CalibratorSilenceMinimum
            | CalibratorAxis::CalibratorVolumeMinimum
            | CalibratorAxis::CalibratorBlanknessMinimum => (0.0, 60.0, 0.5),
            CalibratorAxis::CalibratorVolumeThreshold => (0.0, 30.0, 20.0),
            CalibratorAxis::CalibratorVolumeInterval => (0.1, 5.0, 2.0),
            CalibratorAxis::CalibratorBlanknessSaturation
            | CalibratorAxis::CalibratorBlanknessBrightness => (0.0, 1.0, 0.0),
            CalibratorAxis::CalibratorBlanknessTolerance => (0.0, 0.5, 0.05),
            CalibratorAxis::CalibratorBlanknessCoverage => (0.5, 1.0, 0.98),
            CalibratorAxis::CalibratorFadeThreshold => (0.0, 30.0, 8.5),
            CalibratorAxis::CalibratorFadeMinimum => (0.05, 5.0, 0.10),
            CalibratorAxis::CalibratorFadeInterval => (0.5, 15.0, 5.0),
            CalibratorAxis::CalibratorBlanknessHue => {
                return CalibratorBounds::CalibratorBoundsExclusion {
                    calibrator_bounds_minimum: 0.0,
                    calibrator_bounds_limit: 360.0,
                    calibrator_bounds_default: 0.0,
                };
            }
        };
    CalibratorBounds::CalibratorBoundsInclusion {
        calibrator_bounds_minimum,
        calibrator_bounds_maximum,
        calibrator_bounds_default,
    }
}

pub(super) fn calibrator_threshold_resolve(
    calibrator_sensitivity: f64,
) -> Result<f64, CalibratorRefusal> {
    if !calibrator_sensitivity.is_finite() {
        return Err(CalibratorRefusal::CalibratorNonfiniteRefusal(
            CalibratorAxis::CalibratorSceneSensitivity,
        ));
    }

    Ok((12.0 - 9.0 * calibrator_sensitivity / 100.0).clamp(0.0, 100.0))
}
