use super::contract::*;
use cadroue_domain::waybill::contract::{
    AcousticianBand, AcousticianGrain, AcousticianIntent, AcousticianLeveling, AcousticianOutput,
    AcousticianPassbandSetting, AcousticianStage, ColoristBalanceMethod, ColoristIntent,
    ColoristOutput, ColoristPoint, ColoristStage, FramerEdges, FramerFlip, FramerIntent,
    FramerRotation,
};

macro_rules! wharf_variant_convert {
    ($wharf_to:ident, $wharf_from:ident, $wharf_left:ident <=> $wharf_right:ident {
        $($wharf_a:ident <=> $wharf_b:ident),+ $(,)?
    }) => {
        fn $wharf_to(wharf_value: $wharf_left) -> $wharf_right {
            match wharf_value { $($wharf_left::$wharf_a => $wharf_right::$wharf_b,)+ }
        }
        fn $wharf_from(wharf_value: $wharf_right) -> $wharf_left {
            match wharf_value { $($wharf_right::$wharf_b => $wharf_left::$wharf_a,)+ }
        }
    };
}

macro_rules! wharf_record_convert {
    ($wharf_vis:vis $wharf_to:ident, $wharf_from:ident,
     $wharf_left:ident <=> $wharf_right:ident {
        $($wharf_a:ident <=> $wharf_b:ident
          $(: $wharf_kind:ident $wharf_f:ident <=> $wharf_g:ident)?),+ $(,)?
    }) => {
        $wharf_vis fn $wharf_to(wharf_value: $wharf_left) -> $wharf_right {
            $wharf_right {
                $($wharf_b: wharf_record_convert!(
                    @apply wharf_value.$wharf_a $(, $wharf_kind $wharf_f)?
                ),)+
            }
        }
        $wharf_vis fn $wharf_from(wharf_value: $wharf_right) -> $wharf_left {
            $wharf_left {
                $($wharf_a: wharf_record_convert!(
                    @apply wharf_value.$wharf_b $(, $wharf_kind $wharf_g)?
                ),)+
            }
        }
    };
    (@apply $wharf_expr:expr) => { $wharf_expr };
    (@apply $wharf_expr:expr, map $wharf_fn:ident) => { $wharf_fn($wharf_expr) };
    (@apply $wharf_expr:expr, vec $wharf_fn:ident) => {
        $wharf_expr.into_iter().map($wharf_fn).collect()
    };
}

wharf_variant_convert!(
    wharf_rotation_convert, wharf_rotation_read, WharfRotation <=> FramerRotation {
    WharfRotationAbsence <=> FramerRotationAbsence,
    WharfClockwiseRotation <=> FramerClockwiseRotation,
    WharfRotationHalf <=> FramerRotationHalf,
    WharfCounterclockwiseRotation <=> FramerCounterclockwiseRotation,
});

wharf_variant_convert!(
    wharf_balance_convert, wharf_balance_read, WharfBalanceMethod <=> ColoristBalanceMethod {
    WharfMethodAverage <=> ColoristMethodAverage,
    WharfMethodExtremum <=> ColoristMethodExtremum,
    WharfMethodMedian <=> ColoristMethodMedian,
});

wharf_variant_convert!(
    wharf_grain_convert, wharf_grain_read, WharfGrain <=> AcousticianGrain {
    WharfGrainWhite <=> AcousticianGrainWhite,
    WharfGrainVinyl <=> AcousticianGrainVinyl,
    WharfGrainShellac <=> AcousticianGrainShellac,
});

wharf_record_convert!(
    wharf_edges_convert, wharf_edges_read, WharfEdges <=> FramerEdges {
    wharf_left_edge <=> framer_left_edge,
    wharf_top_edge <=> framer_top_edge,
    wharf_right_edge <=> framer_right_edge,
    wharf_bottom_edge <=> framer_bottom_edge,
});

wharf_record_convert!(
    wharf_flip_convert, wharf_flip_read, WharfFlip <=> FramerFlip {
    wharf_horizontal_flip <=> framer_horizontal_flip,
    wharf_vertical_flip <=> framer_vertical_flip,
});

wharf_record_convert!(
    pub(super) wharf_crop_convert, wharf_crop_read, WharfCrop <=> FramerIntent {
    wharf_crop_edges <=> framer_intent_edges : map wharf_edges_convert <=> wharf_edges_read,
    wharf_crop_rotation <=> framer_intent_rotation
        : map wharf_rotation_convert <=> wharf_rotation_read,
    wharf_crop_flip <=> framer_intent_flip : map wharf_flip_convert <=> wharf_flip_read,
});

wharf_record_convert!(
    wharf_point_convert, wharf_point_read, WharfPoint <=> ColoristPoint {
    wharf_point_input <=> colorist_point_input,
    wharf_point_output <=> colorist_point_output,
});

wharf_record_convert!(
    wharf_band_convert, wharf_band_read, WharfBand <=> AcousticianBand {
    wharf_band_frequency <=> acoustician_band_frequency,
    wharf_band_gain <=> acoustician_band_gain,
});

wharf_record_convert!(
    wharf_leveling_convert, wharf_leveling_read, WharfLeveling <=> AcousticianLeveling {
    wharf_leveling_target <=> acoustician_leveling_target,
    wharf_leveling_peak <=> acoustician_leveling_peak,
    wharf_leveling_range <=> acoustician_leveling_range,
    wharf_dual_switch <=> acoustician_dual_switch,
    wharf_leveling_frame <=> acoustician_leveling_frame,
    wharf_leveling_gauss <=> acoustician_leveling_gauss,
    wharf_leveling_gain <=> acoustician_leveling_gain,
    wharf_leveling_compress <=> acoustician_leveling_compress,
});

wharf_record_convert!(
    wharf_setting_convert, wharf_setting_read, WharfFilterSetting <=> AcousticianPassbandSetting {
    wharf_filter_frequency <=> acoustician_passband_frequency,
    wharf_filter_stages <=> acoustician_passband_stages,
    wharf_filter_poles <=> acoustician_passband_poles,
    wharf_filter_resonance <=> acoustician_passband_resonance,
});

wharf_record_convert!(
    wharf_output_convert, wharf_output_read, WharfColorOutput <=> ColoristOutput {
    wharf_output_activity <=> colorist_output_activity,
    wharf_output_stage <=> colorist_output_stage : map wharf_effect_convert <=> wharf_effect_read,
});

wharf_record_convert!(
    wharf_sound_convert, wharf_sound_read, WharfAudioOutput <=> AcousticianOutput {
    wharf_audio_activity <=> acoustician_output_activity,
    wharf_audio_stage <=> acoustician_output_stage
        : map wharf_channel_convert <=> wharf_channel_read,
});

wharf_record_convert!(
    pub(super) wharf_color_convert, wharf_color_read, WharfColorIntent <=> ColoristIntent {
    wharf_color_steps <=> colorist_intent_steps : vec wharf_output_convert <=> wharf_output_read,
});

wharf_record_convert!(
    pub(super) wharf_audio_convert, wharf_audio_read, WharfAudioIntent <=> AcousticianIntent {
    wharf_audio_steps <=> acoustician_intent_steps : vec wharf_sound_convert <=> wharf_sound_read,
    wharf_audio_skip <=> acoustician_intent_skip,
});

fn wharf_effect_convert(wharf_value: WharfColorStage) -> ColoristStage {
    use ColoristStage::*;
    use WharfColorStage::*;
    match wharf_value {
        WharfStageBalance {
            wharf_stage_method,
            wharf_stage_saturation,
        } => ColoristStageBalance {
            colorist_stage_method: wharf_balance_convert(wharf_stage_method),
            colorist_stage_saturation: wharf_stage_saturation,
        },
        WharfStageManual {
            wharf_stage_saturation,
            wharf_stage_red,
            wharf_stage_green,
            wharf_stage_blue,
        } => ColoristStageManual {
            colorist_stage_saturation: wharf_stage_saturation,
            colorist_stage_red: wharf_stage_red,
            colorist_stage_green: wharf_stage_green,
            colorist_stage_blue: wharf_stage_blue,
        },
        WharfStageExposure { wharf_stage_value } => ColoristStageExposure {
            colorist_stage_value: wharf_stage_value,
        },
        WharfStageBrightness { wharf_stage_value } => ColoristStageBrightness {
            colorist_stage_value: wharf_stage_value,
        },
        WharfStageContrast { wharf_stage_value } => ColoristStageContrast {
            colorist_stage_value: wharf_stage_value,
        },
        WharfStageGamma {
            wharf_stage_gamma,
            wharf_stage_red,
            wharf_stage_green,
            wharf_stage_blue,
            wharf_stage_highlight,
        } => ColoristStageGamma {
            colorist_stage_gamma: wharf_stage_gamma,
            colorist_stage_red: wharf_stage_red,
            colorist_stage_green: wharf_stage_green,
            colorist_stage_blue: wharf_stage_blue,
            colorist_stage_highlight: wharf_stage_highlight,
        },
        WharfStageSaturation { wharf_stage_value } => ColoristStageSaturation {
            colorist_stage_value: wharf_stage_value,
        },
        WharfStageCurve {
            wharf_stage_master,
            wharf_stage_red,
            wharf_stage_green,
            wharf_stage_blue,
        } => ColoristStageCurve {
            colorist_stage_master: wharf_stage_master
                .into_iter()
                .map(wharf_point_convert)
                .collect(),
            colorist_stage_red: wharf_stage_red
                .into_iter()
                .map(wharf_point_convert)
                .collect(),
            colorist_stage_green: wharf_stage_green
                .into_iter()
                .map(wharf_point_convert)
                .collect(),
            colorist_stage_blue: wharf_stage_blue
                .into_iter()
                .map(wharf_point_convert)
                .collect(),
        },
    }
}

fn wharf_effect_read(wharf_value: ColoristStage) -> WharfColorStage {
    use ColoristStage::*;
    use WharfColorStage::*;
    match wharf_value {
        ColoristStageBalance {
            colorist_stage_method,
            colorist_stage_saturation,
        } => WharfStageBalance {
            wharf_stage_method: wharf_balance_read(colorist_stage_method),
            wharf_stage_saturation: colorist_stage_saturation,
        },
        ColoristStageManual {
            colorist_stage_saturation,
            colorist_stage_red,
            colorist_stage_green,
            colorist_stage_blue,
        } => WharfStageManual {
            wharf_stage_saturation: colorist_stage_saturation,
            wharf_stage_red: colorist_stage_red,
            wharf_stage_green: colorist_stage_green,
            wharf_stage_blue: colorist_stage_blue,
        },
        ColoristStageExposure {
            colorist_stage_value,
        } => WharfStageExposure {
            wharf_stage_value: colorist_stage_value,
        },
        ColoristStageBrightness {
            colorist_stage_value,
        } => WharfStageBrightness {
            wharf_stage_value: colorist_stage_value,
        },
        ColoristStageContrast {
            colorist_stage_value,
        } => WharfStageContrast {
            wharf_stage_value: colorist_stage_value,
        },
        ColoristStageGamma {
            colorist_stage_gamma,
            colorist_stage_red,
            colorist_stage_green,
            colorist_stage_blue,
            colorist_stage_highlight,
        } => WharfStageGamma {
            wharf_stage_gamma: colorist_stage_gamma,
            wharf_stage_red: colorist_stage_red,
            wharf_stage_green: colorist_stage_green,
            wharf_stage_blue: colorist_stage_blue,
            wharf_stage_highlight: colorist_stage_highlight,
        },
        ColoristStageSaturation {
            colorist_stage_value,
        } => WharfStageSaturation {
            wharf_stage_value: colorist_stage_value,
        },
        ColoristStageCurve {
            colorist_stage_master,
            colorist_stage_red,
            colorist_stage_green,
            colorist_stage_blue,
        } => WharfStageCurve {
            wharf_stage_master: colorist_stage_master
                .into_iter()
                .map(wharf_point_read)
                .collect(),
            wharf_stage_red: colorist_stage_red
                .into_iter()
                .map(wharf_point_read)
                .collect(),
            wharf_stage_green: colorist_stage_green
                .into_iter()
                .map(wharf_point_read)
                .collect(),
            wharf_stage_blue: colorist_stage_blue
                .into_iter()
                .map(wharf_point_read)
                .collect(),
        },
    }
}

fn wharf_channel_convert(wharf_value: WharfAudioStage) -> AcousticianStage {
    use AcousticianStage::*;
    use WharfAudioStage::*;
    match wharf_value {
        WharfStageVolume { wharf_audio_gain } => AcousticianStageVolume {
            acoustician_output_gain: wharf_audio_gain,
        },
        WharfStageLoudness(wharf_entry) => {
            AcousticianStageLoudness(wharf_leveling_convert(wharf_entry))
        }
        WharfStageDynamics(wharf_entry) => {
            AcousticianStageDynamics(wharf_leveling_convert(wharf_entry))
        }
        WharfStageNoise {
            wharf_audio_reduction,
            wharf_audio_threshold,
            wharf_audio_track,
            wharf_audio_grain,
            wharf_audio_smoothness,
            wharf_audio_adaptivity,
            wharf_audio_residual,
        } => AcousticianStageNoise {
            acoustician_output_reduction: wharf_audio_reduction,
            acoustician_output_threshold: wharf_audio_threshold,
            acoustician_output_track: wharf_audio_track,
            acoustician_output_grain: wharf_grain_convert(wharf_audio_grain),
            acoustician_output_smoothness: wharf_audio_smoothness,
            acoustician_output_adaptivity: wharf_audio_adaptivity,
            acoustician_output_residual: wharf_audio_residual,
        },
        WharfStageHighpass(wharf_entry) => {
            AcousticianStageHighpass(wharf_setting_convert(wharf_entry))
        }
        WharfStageLowpass(wharf_entry) => {
            AcousticianStageLowpass(wharf_setting_convert(wharf_entry))
        }
        WharfStageEqualizer { wharf_audio_bands } => AcousticianStageEqualizer {
            acoustician_output_bands: wharf_audio_bands
                .into_iter()
                .map(wharf_band_convert)
                .collect(),
        },
    }
}

fn wharf_channel_read(wharf_value: AcousticianStage) -> WharfAudioStage {
    use AcousticianStage::*;
    use WharfAudioStage::*;
    match wharf_value {
        AcousticianStageVolume {
            acoustician_output_gain,
        } => WharfStageVolume {
            wharf_audio_gain: acoustician_output_gain,
        },
        AcousticianStageLoudness(wharf_entry) => {
            WharfStageLoudness(wharf_leveling_read(wharf_entry))
        }
        AcousticianStageDynamics(wharf_entry) => {
            WharfStageDynamics(wharf_leveling_read(wharf_entry))
        }
        AcousticianStageNoise {
            acoustician_output_reduction,
            acoustician_output_threshold,
            acoustician_output_track,
            acoustician_output_grain,
            acoustician_output_smoothness,
            acoustician_output_adaptivity,
            acoustician_output_residual,
        } => WharfStageNoise {
            wharf_audio_reduction: acoustician_output_reduction,
            wharf_audio_threshold: acoustician_output_threshold,
            wharf_audio_track: acoustician_output_track,
            wharf_audio_grain: wharf_grain_read(acoustician_output_grain),
            wharf_audio_smoothness: acoustician_output_smoothness,
            wharf_audio_adaptivity: acoustician_output_adaptivity,
            wharf_audio_residual: acoustician_output_residual,
        },
        AcousticianStageHighpass(wharf_entry) => {
            WharfStageHighpass(wharf_setting_read(wharf_entry))
        }
        AcousticianStageLowpass(wharf_entry) => WharfStageLowpass(wharf_setting_read(wharf_entry)),
        AcousticianStageEqualizer {
            acoustician_output_bands,
        } => WharfStageEqualizer {
            wharf_audio_bands: acoustician_output_bands
                .into_iter()
                .map(wharf_band_read)
                .collect(),
        },
    }
}
