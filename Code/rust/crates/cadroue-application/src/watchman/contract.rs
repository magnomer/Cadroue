use alloc::{string::String, sync::Arc, vec::Vec};

use crate::marshal::contract::{MarshalStatus, MarshalToken, MarshalWake};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[allow(clippy::enum_variant_names)]
pub enum WatchmanStillnessMode {
    WatchmanStillnessExclusion,
    WatchmanStillnessInclusion,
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

#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(clippy::enum_variant_names)]
pub enum WatchmanStage {
    WatchmanStageBlankness {
        watchman_stage_minimum: f64,
        watchman_stage_coverage: f64,
        watchman_stage_tolerance: f64,
        watchman_stage_matte: Option<[u8; 3]>,
    },
    WatchmanStageScene {
        watchman_stage_sensitivity: f64,
        watchman_stage_minimum: f64,
    },
    WatchmanStageStillness {
        watchman_stage_tolerance: f64,
        watchman_stage_minimum: f64,
        watchman_stage_mode: WatchmanStillnessMode,
    },
    WatchmanStageLuminance {
        watchman_stage_threshold: f64,
        watchman_stage_interval: f64,
        watchman_stage_minimum: f64,
        watchman_stage_sampling: WatchmanLuminanceMode,
    },
    WatchmanStageSilence {
        watchman_stage_threshold: f64,
        watchman_stage_minimum: f64,
    },
    WatchmanStageVolume {
        watchman_stage_threshold: f64,
        watchman_stage_interval: f64,
        watchman_stage_minimum: f64,
        watchman_stage_metric: WatchmanMetricMode,
    },
    WatchmanStageFade {
        watchman_stage_threshold: f64,
        watchman_stage_interval: f64,
        watchman_stage_minimum: f64,
        watchman_stage_edge: bool,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct WatchmanOrder {
    pub watchman_order_encoder: String,
    pub watchman_order_path: String,
    pub watchman_order_duration: f64,
    pub watchman_order_stages: Vec<WatchmanStage>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WatchmanPiece {
    pub watchman_piece_origin: u128,
    pub watchman_piece_end: u128,
    pub watchman_piece_concealment: bool,
    pub watchman_piece_detection: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WatchmanExit {
    pub watchman_exit_code: i32,
    pub watchman_exit_key: String,
    pub watchman_exit_symbol: Option<String>,
    pub watchman_exit_visibility: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[allow(clippy::enum_variant_names)]
pub enum WatchmanRefusal {
    WatchmanRefusalCancellation,
    WatchmanRefusalFailure(String),
    WatchmanRefusalExit(WatchmanExit, String),
    WatchmanRefusalCeiling,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[allow(clippy::enum_variant_names)]
pub enum WatchmanAxis {
    WatchmanSceneSensitivity,
    WatchmanSceneMinimum,
    WatchmanStillnessTolerance,
    WatchmanStillnessMinimum,
    WatchmanLuminanceThreshold,
    WatchmanLuminanceInterval,
    WatchmanLuminanceMinimum,
    WatchmanSilenceThreshold,
    WatchmanSilenceMinimum,
    WatchmanVolumeThreshold,
    WatchmanVolumeInterval,
    WatchmanVolumeMinimum,
    WatchmanBlanknessHue,
    WatchmanBlanknessSaturation,
    WatchmanBlanknessBrightness,
    WatchmanBlanknessTolerance,
    WatchmanBlanknessCoverage,
    WatchmanBlanknessMinimum,
    WatchmanFadeThreshold,
    WatchmanFadeMinimum,
    WatchmanFadeInterval,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WatchmanBounds {
    pub watchman_bounds_minimum: f64,
    pub watchman_bounds_maximum: f64,
    pub watchman_bounds_default: f64,
}

pub type WatchmanReply = Result<Vec<WatchmanPiece>, WatchmanRefusal>;

pub type WatchmanFraction = Arc<dyn Fn(f64) + Send + Sync>;

pub trait WatchmanContract {
    fn watchman_work_start(
        &self,
        watchman_order: WatchmanOrder,
        watchman_fraction: WatchmanFraction,
        watchman_wake: Option<MarshalWake<WatchmanReply>>,
    ) -> Result<MarshalToken, String>;

    fn watchman_work_cancel(&self, watchman_token: MarshalToken) -> MarshalStatus;

    fn watchman_drain_run(
        &self,
        watchman_token_list: &[MarshalToken],
        watchman_timeout: u64,
    ) -> Vec<MarshalStatus>;

    fn watchman_bounds_read(watchman_axis: WatchmanAxis) -> WatchmanBounds;
}
