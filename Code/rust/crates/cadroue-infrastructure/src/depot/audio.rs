use super::representation::*;
use alloc::vec;
use cadroue_domain::waybill::contract::{
    AcousticianBand, AcousticianGrain, AcousticianIntent, AcousticianLeveling, AcousticianOutput,
    AcousticianPassbandSetting, AcousticianStage,
};
use serde_json::Value;

depot_record_build!(
    depot_band_format,
    depot_band_parse,
    AcousticianBand {
        acoustician_band_frequency: float,
        acoustician_band_gain: float,
    }
);

depot_variant_build!(
    depot_grain_format,
    depot_grain_parse,
    AcousticianGrain,
    [
        AcousticianGrainWhite,
        AcousticianGrainVinyl,
        AcousticianGrainShellac,
    ]
);

depot_record_build!(
    depot_leveling_format,
    depot_leveling_parse,
    AcousticianLeveling {
        acoustician_leveling_target: float,
        acoustician_leveling_peak: float,
        acoustician_leveling_range: float,
        acoustician_dual_switch: scalar,
        acoustician_leveling_frame: float,
        acoustician_leveling_gauss: float,
        acoustician_leveling_gain: float,
        acoustician_leveling_compress: float,
    }
);

depot_record_build!(
    depot_filter_format,
    depot_filter_parse,
    AcousticianPassbandSetting {
        acoustician_passband_frequency: float,
        acoustician_passband_stages: scalar,
        acoustician_passband_poles: scalar,
        acoustician_passband_resonance: float,
    }
);

fn depot_stage_format(depot_item: &AcousticianStage) -> Option<Value> {
    Some(Value::Array(match depot_item {
        AcousticianStage::AcousticianStageVolume {
            acoustician_output_gain,
        } => vec![
            "AcousticianStageVolume".into(),
            depot_float_format(acoustician_output_gain)?,
        ],
        AcousticianStage::AcousticianStageLoudness(depot_value) => vec![
            "AcousticianStageLoudness".into(),
            depot_leveling_format(depot_value)?,
        ],
        AcousticianStage::AcousticianStageDynamics(depot_value) => vec![
            "AcousticianStageDynamics".into(),
            depot_leveling_format(depot_value)?,
        ],
        AcousticianStage::AcousticianStageNoise {
            acoustician_output_reduction,
            acoustician_output_threshold,
            acoustician_output_track,
            acoustician_output_grain,
            acoustician_output_smoothness,
            acoustician_output_adaptivity,
            acoustician_output_residual,
        } => vec![
            "AcousticianStageNoise".into(),
            depot_float_format(acoustician_output_reduction)?,
            depot_float_format(acoustician_output_threshold)?,
            depot_scalar_format(acoustician_output_track)?,
            depot_grain_format(acoustician_output_grain)?,
            depot_float_format(acoustician_output_smoothness)?,
            depot_float_format(acoustician_output_adaptivity)?,
            depot_float_format(acoustician_output_residual)?,
        ],
        AcousticianStage::AcousticianStageHighpass(depot_value) => vec![
            "AcousticianStageHighpass".into(),
            depot_filter_format(depot_value)?,
        ],
        AcousticianStage::AcousticianStageLowpass(depot_value) => vec![
            "AcousticianStageLowpass".into(),
            depot_filter_format(depot_value)?,
        ],
        AcousticianStage::AcousticianStageEqualizer {
            acoustician_output_bands,
        } => vec![
            "AcousticianStageEqualizer".into(),
            depot_list_format(acoustician_output_bands, depot_band_format)?,
        ],
    }))
}

fn depot_stage_parse(depot_value: Value) -> Option<AcousticianStage> {
    let mut depot_list = depot_array_read(depot_value)?;
    let depot_item = match depot_list.next()?.as_str()? {
        "AcousticianStageVolume" => AcousticianStage::AcousticianStageVolume {
            acoustician_output_gain: depot_float_parse(depot_list.next()?)?,
        },
        "AcousticianStageLoudness" => {
            AcousticianStage::AcousticianStageLoudness(depot_leveling_parse(depot_list.next()?)?)
        }
        "AcousticianStageDynamics" => {
            AcousticianStage::AcousticianStageDynamics(depot_leveling_parse(depot_list.next()?)?)
        }
        "AcousticianStageNoise" => AcousticianStage::AcousticianStageNoise {
            acoustician_output_reduction: depot_float_parse(depot_list.next()?)?,
            acoustician_output_threshold: depot_float_parse(depot_list.next()?)?,
            acoustician_output_track: depot_scalar_parse(depot_list.next()?)?,
            acoustician_output_grain: depot_grain_parse(depot_list.next()?)?,
            acoustician_output_smoothness: depot_float_parse(depot_list.next()?)?,
            acoustician_output_adaptivity: depot_float_parse(depot_list.next()?)?,
            acoustician_output_residual: depot_float_parse(depot_list.next()?)?,
        },
        "AcousticianStageHighpass" => {
            AcousticianStage::AcousticianStageHighpass(depot_filter_parse(depot_list.next()?)?)
        }
        "AcousticianStageLowpass" => {
            AcousticianStage::AcousticianStageLowpass(depot_filter_parse(depot_list.next()?)?)
        }
        "AcousticianStageEqualizer" => AcousticianStage::AcousticianStageEqualizer {
            acoustician_output_bands: depot_list_parse(depot_list.next()?, depot_band_parse)?,
        },
        _ => return None,
    };
    depot_list.next().is_none().then_some(depot_item)
}

depot_record_build!(
    depot_output_format,
    depot_output_parse,
    AcousticianOutput {
        acoustician_output_activity: scalar,
        acoustician_output_stage: (depot_stage_format, depot_stage_parse),
    }
);

depot_record_build!(pub(super) depot_intent_format, depot_intent_parse, AcousticianIntent {
    acoustician_intent_steps: (list: depot_output_format, depot_output_parse),
    acoustician_intent_skip: scalar,
});
