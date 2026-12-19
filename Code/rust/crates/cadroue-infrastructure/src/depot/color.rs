use super::representation::*;
use alloc::vec;
use cadroue_domain::waybill::contract::{
    ColoristBalanceMethod, ColoristIntent, ColoristOutput, ColoristPoint, ColoristStage,
};
use serde_json::Value;

depot_record_build!(
    depot_point_format,
    depot_point_parse,
    ColoristPoint {
        colorist_point_input: float,
        colorist_point_output: float,
    }
);

depot_variant_build!(
    depot_balance_format,
    depot_balance_parse,
    ColoristBalanceMethod,
    [
        ColoristMethodAverage,
        ColoristMethodExtremum,
        ColoristMethodMedian,
    ]
);

fn depot_stage_format(depot_item: &ColoristStage) -> Option<Value> {
    Some(Value::Array(match depot_item {
        ColoristStage::ColoristStageBalance {
            colorist_stage_method,
            colorist_stage_saturation,
        } => vec![
            "ColoristStageBalance".into(),
            depot_balance_format(colorist_stage_method)?,
            depot_float_format(colorist_stage_saturation)?,
        ],
        ColoristStage::ColoristStageManual {
            colorist_stage_saturation,
            colorist_stage_red,
            colorist_stage_green,
            colorist_stage_blue,
        } => vec![
            "ColoristStageManual".into(),
            depot_float_format(colorist_stage_saturation)?,
            depot_float_format(colorist_stage_red)?,
            depot_float_format(colorist_stage_green)?,
            depot_float_format(colorist_stage_blue)?,
        ],
        ColoristStage::ColoristStageExposure {
            colorist_stage_value,
        } => vec![
            "ColoristStageExposure".into(),
            depot_float_format(colorist_stage_value)?,
        ],
        ColoristStage::ColoristStageBrightness {
            colorist_stage_value,
        } => vec![
            "ColoristStageBrightness".into(),
            depot_float_format(colorist_stage_value)?,
        ],
        ColoristStage::ColoristStageContrast {
            colorist_stage_value,
        } => vec![
            "ColoristStageContrast".into(),
            depot_float_format(colorist_stage_value)?,
        ],
        ColoristStage::ColoristStageGamma {
            colorist_stage_gamma,
            colorist_stage_red,
            colorist_stage_green,
            colorist_stage_blue,
            colorist_stage_highlight,
        } => vec![
            "ColoristStageGamma".into(),
            depot_float_format(colorist_stage_gamma)?,
            depot_float_format(colorist_stage_red)?,
            depot_float_format(colorist_stage_green)?,
            depot_float_format(colorist_stage_blue)?,
            depot_float_format(colorist_stage_highlight)?,
        ],
        ColoristStage::ColoristStageSaturation {
            colorist_stage_value,
        } => vec![
            "ColoristStageSaturation".into(),
            depot_float_format(colorist_stage_value)?,
        ],
        ColoristStage::ColoristStageCurve {
            colorist_stage_master,
            colorist_stage_red,
            colorist_stage_green,
            colorist_stage_blue,
        } => vec![
            "ColoristStageCurve".into(),
            depot_list_format(colorist_stage_master, depot_point_format)?,
            depot_list_format(colorist_stage_red, depot_point_format)?,
            depot_list_format(colorist_stage_green, depot_point_format)?,
            depot_list_format(colorist_stage_blue, depot_point_format)?,
        ],
    }))
}

fn depot_stage_parse(depot_value: Value) -> Option<ColoristStage> {
    let mut depot_list = depot_array_read(depot_value)?;
    let depot_item = match depot_list.next()?.as_str()? {
        "ColoristStageBalance" => ColoristStage::ColoristStageBalance {
            colorist_stage_method: depot_balance_parse(depot_list.next()?)?,
            colorist_stage_saturation: depot_float_parse(depot_list.next()?)?,
        },
        "ColoristStageManual" => ColoristStage::ColoristStageManual {
            colorist_stage_saturation: depot_float_parse(depot_list.next()?)?,
            colorist_stage_red: depot_float_parse(depot_list.next()?)?,
            colorist_stage_green: depot_float_parse(depot_list.next()?)?,
            colorist_stage_blue: depot_float_parse(depot_list.next()?)?,
        },
        "ColoristStageExposure" => ColoristStage::ColoristStageExposure {
            colorist_stage_value: depot_float_parse(depot_list.next()?)?,
        },
        "ColoristStageBrightness" => ColoristStage::ColoristStageBrightness {
            colorist_stage_value: depot_float_parse(depot_list.next()?)?,
        },
        "ColoristStageContrast" => ColoristStage::ColoristStageContrast {
            colorist_stage_value: depot_float_parse(depot_list.next()?)?,
        },
        "ColoristStageGamma" => ColoristStage::ColoristStageGamma {
            colorist_stage_gamma: depot_float_parse(depot_list.next()?)?,
            colorist_stage_red: depot_float_parse(depot_list.next()?)?,
            colorist_stage_green: depot_float_parse(depot_list.next()?)?,
            colorist_stage_blue: depot_float_parse(depot_list.next()?)?,
            colorist_stage_highlight: depot_float_parse(depot_list.next()?)?,
        },
        "ColoristStageSaturation" => ColoristStage::ColoristStageSaturation {
            colorist_stage_value: depot_float_parse(depot_list.next()?)?,
        },
        "ColoristStageCurve" => ColoristStage::ColoristStageCurve {
            colorist_stage_master: depot_list_parse(depot_list.next()?, depot_point_parse)?,
            colorist_stage_red: depot_list_parse(depot_list.next()?, depot_point_parse)?,
            colorist_stage_green: depot_list_parse(depot_list.next()?, depot_point_parse)?,
            colorist_stage_blue: depot_list_parse(depot_list.next()?, depot_point_parse)?,
        },
        _ => return None,
    };
    depot_list.next().is_none().then_some(depot_item)
}

depot_record_build!(
    depot_output_format,
    depot_output_parse,
    ColoristOutput {
        colorist_output_activity: scalar,
        colorist_output_stage: (depot_stage_format, depot_stage_parse),
    }
);

depot_record_build!(pub(super) depot_intent_format, depot_intent_parse, ColoristIntent {
    colorist_intent_steps: (list: depot_output_format, depot_output_parse),
});
