use alloc::string::String;

use super::color::{RegimenColor, RegimenColorRetention};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegimenBalanceMethod {
    RegimenBalanceAverage,
    RegimenBalanceExtremum,
    RegimenBalanceMedian,
    RegimenBalanceManual,
}

pub(in crate::regimen) const REGIMEN_BALANCE_SATURATION: [f64; 2] = [0.0, 300.0];
pub(in crate::regimen) const REGIMEN_BALANCE_GAIN: [f64; 2] = [0.0, 2.0];
pub(in crate::regimen) const REGIMEN_SAMPLE_MINIMUM: f64 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegimenBalance {
    pub regimen_balance_activity: bool,
    pub regimen_balance_method: RegimenBalanceMethod,
    pub regimen_balance_saturation: f64,
    pub regimen_balance_gain: [f64; 3],
    pub regimen_balance_sample: Option<[u8; 3]>,
}

impl Default for RegimenBalance {
    fn default() -> Self {
        Self {
            regimen_balance_activity: false,
            regimen_balance_method: RegimenBalanceMethod::RegimenBalanceMedian,
            regimen_balance_saturation: 100.0,
            regimen_balance_gain: [1.0, 1.0, 1.0],
            regimen_balance_sample: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RegimenBalanceAction {
    RegimenBalanceSelection(RegimenBalanceMethod),
    RegimenBalanceSaturation(f64),
    RegimenBalanceOrigin,
    RegimenBalancePick {
        regimen_sample: [u8; 3],
        regimen_balance_white: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegimenVerification {
    RegimenVerificationAbsence,
    RegimenVerificationProbe,
    RegimenVerificationDenial(crate::roundsman::contract::RoundsmanDenial),
    RegimenVerificationFailure,
    RegimenVerificationSuccess,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegimenCapability {
    pub regimen_verification: RegimenVerification,
    pub regimen_manual_capability: bool,
    pub regimen_automatic_capability: bool,
    pub regimen_sample_capability: bool,
    pub regimen_crop_capability: bool,
    pub regimen_rotation_capability: bool,
    pub regimen_flip_capability: bool,
    pub regimen_balance_capability: bool,
    pub regimen_exposure_capability: bool,
    pub regimen_brightness_capability: bool,
    pub regimen_contrast_capability: bool,
    pub regimen_gamma_capability: bool,
    pub regimen_saturation_capability: bool,
    pub regimen_curve_capability: bool,
}

impl Default for RegimenCapability {
    fn default() -> Self {
        Self {
            regimen_verification: RegimenVerification::RegimenVerificationAbsence,
            regimen_manual_capability: false,
            regimen_automatic_capability: false,
            regimen_sample_capability: false,
            regimen_crop_capability: true,
            regimen_rotation_capability: true,
            regimen_flip_capability: true,
            regimen_balance_capability: false,
            regimen_exposure_capability: false,
            regimen_brightness_capability: false,
            regimen_contrast_capability: false,
            regimen_gamma_capability: false,
            regimen_saturation_capability: false,
            regimen_curve_capability: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CropboxRetention {
    pub cropbox_crop_retention: bool,
    pub cropbox_skip_retention: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CropboxSource {
    pub cropbox_source_width: i32,
    pub cropbox_source_height: i32,
    pub cropbox_source_video: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CropboxBounds {
    pub cropbox_bound_abscissa: i32,
    pub cropbox_bound_ordinate: i32,
    pub cropbox_bound_width: i32,
    pub cropbox_bound_height: i32,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CropboxGesture {
    pub cropbox_gesture_bounds: CropboxBounds,
    pub cropbox_gesture_axis: i32,
    pub cropbox_horizontal_anchor: i32,
    pub cropbox_vertical_anchor: i32,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FramerRotation {
    #[default]
    FramerRotationAbsence,
    FramerClockwiseRotation,
    FramerRotationHalf,
    FramerCounterclockwiseRotation,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FramerEdges {
    pub framer_left_edge: u32,
    pub framer_top_edge: u32,
    pub framer_right_edge: u32,
    pub framer_bottom_edge: u32,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FramerFlip {
    pub framer_horizontal_flip: bool,
    pub framer_vertical_flip: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FramerIntent {
    pub framer_intent_edges: FramerEdges,
    pub framer_intent_rotation: FramerRotation,
    pub framer_intent_flip: FramerFlip,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CropboxPlan {
    pub cropbox_left_edge: u32,
    pub cropbox_top_edge: u32,
    pub cropbox_right_edge: u32,
    pub cropbox_bottom_edge: u32,
    pub cropbox_rotation: FramerRotation,
    pub cropbox_horizontal_flip: bool,
    pub cropbox_vertical_flip: bool,
    pub cropbox_activation: bool,
    pub cropbox_ratio_fixation: bool,
    pub cropbox_ratio_tolerance: bool,
    pub cropbox_ratio_width: u32,
    pub cropbox_ratio_height: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegimenSection {
    RegimenSectionCrop,
    RegimenSectionSkip,
    RegimenSectionBalance,
    RegimenSectionExposure,
    RegimenSectionBrightness,
    RegimenSectionContrast,
    RegimenSectionGamma,
    RegimenSectionSaturation,
    RegimenSectionCurve,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegimenTurn {
    RegimenTurnAbsence,
    RegimenTurnQuarter,
    RegimenTurnHalf,
    RegimenTurnReverse,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegimenSlot {
    RegimenLeftSlot,
    RegimenTopSlot,
    RegimenRightSlot,
    RegimenBottomSlot,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegimenOption {
    RegimenOptionRatio(u32, u32),
    RegimenOptionTurn(RegimenTurn),
    RegimenOptionOrigin,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegimenFlag {
    RegimenFlagFixation,
    RegimenFlagTolerance,
    RegimenHorizontalFlag,
    RegimenVerticalFlag,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RegimenStanding {
    RegimenStandingRevision,
    RegimenStandingParity,
    RegimenStandingPropagation(String),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegimenRefusal {
    RegimenRefusalAccess,
    RegimenRefusalCapability,
    RegimenRefusalSource,
    RegimenRefusalInput,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RegimenSnapshot {
    pub regimen_path: Option<String>,
    pub regimen_duration: Option<u128>,
    pub regimen_source: CropboxSource,
    pub regimen_access_guard: bool,
    pub regimen_omission: bool,
    pub regimen_plan: CropboxPlan,
    pub regimen_balance: RegimenBalance,
    pub regimen_color: RegimenColor,
    pub regimen_capability: RegimenCapability,
    pub regimen_retention: CropboxRetention,
    pub regimen_balance_retention: Option<RegimenBalance>,
    pub regimen_color_retention: RegimenColorRetention,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegimenVerdict {
    pub regimen_standing_kind: RegimenStanding,
    pub regimen_refusal_kind: Option<RegimenRefusal>,
    pub regimen_point_marker: Option<[u8; 16]>,
}
