use alloc::{string::String, vec::Vec};

pub const SURVEYOR_PIECE_CEILING: usize = 5000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SurveyorRange {
    pub surveyor_range_origin: u128,
    pub surveyor_range_end: u128,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SurveyorBoundary {
    pub surveyor_boundary_time: u128,
    pub surveyor_boundary_minimum: u128,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurveyorSample {
    pub surveyor_sample_time: u128,
    pub surveyor_sample_value: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SurveyorSeries {
    pub surveyor_samples: Vec<SurveyorSample>,
    pub surveyor_threshold: f64,
    pub surveyor_interval: f64,
    pub surveyor_minimum: f64,
}

#[derive(Clone, Debug, PartialEq)]
#[allow(clippy::enum_variant_names)]
pub enum SurveyorFinding {
    SurveyorFindingExclusion {
        surveyor_finding_ranges: Vec<SurveyorRange>,
    },
    SurveyorFindingInclusion {
        surveyor_finding_ranges: Vec<SurveyorRange>,
    },
    SurveyorFindingScene {
        surveyor_finding_times: Vec<u128>,
        surveyor_finding_minimum: f64,
    },
    SurveyorFindingLuminance(SurveyorSeries),
    SurveyorFindingVolume(SurveyorSeries),
    SurveyorFindingFade(SurveyorSeries, bool),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SurveyorHarvest {
    pub surveyor_harvest_exclusions: Vec<SurveyorRange>,
    pub surveyor_harvest_inclusions: Vec<SurveyorRange>,
    pub surveyor_harvest_boundaries: Vec<SurveyorBoundary>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SurveyorPiece {
    pub surveyor_piece_origin: u128,
    pub surveyor_piece_end: u128,
    pub surveyor_piece_concealment: bool,
    pub surveyor_piece_detection: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SurveyorRefusal {
    SurveyorRefusalDuration,
    SurveyorRefusalCeiling,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(clippy::enum_variant_names)]
pub enum CalibratorAxis {
    CalibratorSceneSensitivity,
    CalibratorSceneMinimum,
    CalibratorStillnessTolerance,
    CalibratorStillnessMinimum,
    CalibratorLuminanceThreshold,
    CalibratorLuminanceInterval,
    CalibratorLuminanceMinimum,
    CalibratorSilenceThreshold,
    CalibratorSilenceMinimum,
    CalibratorVolumeThreshold,
    CalibratorVolumeInterval,
    CalibratorVolumeMinimum,
    CalibratorBlanknessHue,
    CalibratorBlanknessSaturation,
    CalibratorBlanknessBrightness,
    CalibratorBlanknessTolerance,
    CalibratorBlanknessCoverage,
    CalibratorBlanknessMinimum,
    CalibratorFadeThreshold,
    CalibratorFadeMinimum,
    CalibratorFadeInterval,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(clippy::enum_variant_names)]
pub enum CalibratorBounds {
    CalibratorBoundsInclusion {
        calibrator_bounds_minimum: f64,
        calibrator_bounds_maximum: f64,
        calibrator_bounds_default: f64,
    },
    CalibratorBoundsExclusion {
        calibrator_bounds_minimum: f64,
        calibrator_bounds_limit: f64,
        calibrator_bounds_default: f64,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalibratorRefusal {
    CalibratorNonfiniteRefusal(CalibratorAxis),
}

pub trait SurveyorContract {
    fn surveyor_visibility_check(
        surveyor_origin: u128,
        surveyor_end: u128,
        surveyor_concealment: bool,
    ) -> bool;

    fn surveyor_combine_resolve(
        surveyor_existing_pieces: &[SurveyorPiece],
        surveyor_excluded_ranges: &[SurveyorRange],
        surveyor_kept_ranges: &[SurveyorRange],
        surveyor_combine_boundaries: &[SurveyorBoundary],
        surveyor_combine_duration: u128,
    ) -> Result<Vec<SurveyorPiece>, SurveyorRefusal>;

    fn surveyor_finding_resolve(
        surveyor_findings: Vec<SurveyorFinding>,
        surveyor_duration: u128,
    ) -> SurveyorHarvest;

    fn surveyor_bounds_read(calibrator_axis: CalibratorAxis) -> CalibratorBounds;

    fn surveyor_threshold_resolve(surveyor_sensitivity: f64) -> Result<f64, CalibratorRefusal>;

    fn surveyor_span_resolve(surveyor_seconds: f64) -> u128;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[allow(clippy::enum_variant_names)]
pub enum WatchmanLuminanceMode {
    WatchmanLuminanceCompleteness,
    WatchmanLuminanceStandard,
    WatchmanLuminanceAcceleration,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[allow(clippy::enum_variant_names)]
pub enum WatchmanMetricMode {
    WatchmanMetricLufs,
    WatchmanMetricRms,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WatchmanScanOrder {
    pub watchman_order_encoder: String,
    pub watchman_order_path: String,
    pub watchman_order_duration: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(clippy::enum_variant_names)]
pub enum WatchmanPass {
    WatchmanPassBlankness {
        watchman_pass_minimum: f64,
        watchman_pass_coverage: f64,
        watchman_pass_tolerance: f64,
        watchman_pass_matte: Option<[u8; 3]>,
    },
    WatchmanPassScene {
        watchman_pass_threshold: f64,
    },
    WatchmanPassStillness {
        watchman_pass_tolerance: f64,
        watchman_pass_minimum: f64,
    },
    WatchmanPassLuminance {
        watchman_pass_mode: WatchmanLuminanceMode,
    },
    WatchmanPassSilence {
        watchman_pass_threshold: f64,
        watchman_pass_minimum: f64,
    },
    WatchmanPassVolume {
        watchman_pass_metric: WatchmanMetricMode,
    },
    WatchmanPassFade,
}

#[derive(Clone, Debug, PartialEq)]
#[allow(clippy::enum_variant_names)]
pub enum WatchmanReading {
    WatchmanReadingRanges(Vec<SurveyorRange>),
    WatchmanReadingTimes(Vec<u128>),
    WatchmanReadingSamples(Vec<SurveyorSample>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[allow(clippy::enum_variant_names)]
pub enum WatchmanRefusal {
    WatchmanRefusalCancellation,
    WatchmanRefusalFailure(String),
    WatchmanRefusalExit {
        watchman_exit_code: i32,
        watchman_exit_detail: String,
    },
}

pub trait WatchmanScanPort: Send + Sync {
    fn watchman_pass_scan(
        &self,
        watchman_order: &WatchmanScanOrder,
        watchman_pass: &WatchmanPass,
        watchman_cancellation: &(dyn Fn() -> bool + Send + Sync),
        watchman_fraction: &dyn Fn(f64),
    ) -> Result<WatchmanReading, WatchmanRefusal>;
}
