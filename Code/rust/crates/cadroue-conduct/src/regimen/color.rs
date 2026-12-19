use alloc::string::String;

use cadroue_workbench::regimen::contract::{
    RegimenBalanceAction, RegimenBalanceMethod, RegimenChannel, RegimenColorAction, RegimenRefusal,
    RegimenStanding, RegimenVerdict,
};

pub(super) fn regimen_cursor_check(regimen_sample_cursor: f64) -> bool {
    regimen_sample_cursor.is_finite() && regimen_sample_cursor >= 0.0
}

fn regimen_method_parse(regimen_sample_method: u32) -> Option<RegimenBalanceMethod> {
    match regimen_sample_method {
        0 => Some(RegimenBalanceMethod::RegimenBalanceAverage),
        1 => Some(RegimenBalanceMethod::RegimenBalanceExtremum),
        2 => Some(RegimenBalanceMethod::RegimenBalanceMedian),
        3 => Some(RegimenBalanceMethod::RegimenBalanceManual),
        _ => None,
    }
}

pub(super) fn regimen_sample_check(
    regimen_sample_cursor: f64,
    regimen_abscissa: f64,
    regimen_ordinate: f64,
    regimen_sample_method: u32,
) -> Option<(RegimenBalanceMethod, Option<(f64, f64)>)> {
    let regimen_sample_method = regimen_method_parse(regimen_sample_method)?;
    let regimen_sample_region = (regimen_sample_method
        == RegimenBalanceMethod::RegimenBalanceManual)
        .then_some((regimen_abscissa, regimen_ordinate));
    if !regimen_cursor_check(regimen_sample_cursor)
        || regimen_sample_region.is_some_and(|(regimen_abscissa, regimen_ordinate)| {
            !(0.0..1.0).contains(&regimen_abscissa) || !(0.0..1.0).contains(&regimen_ordinate)
        })
    {
        return None;
    }
    Some((regimen_sample_method, regimen_sample_region))
}

pub(super) fn regimen_balance_parse(
    regimen_balance_code: u32,
    regimen_balance_input: u32,
    regimen_balance_value: f64,
) -> Option<RegimenBalanceAction> {
    if !regimen_balance_value.is_finite() {
        return None;
    }
    match regimen_balance_code {
        0 => Some(RegimenBalanceAction::RegimenBalanceSelection(
            regimen_method_parse(regimen_balance_input)?,
        )),
        1 => Some(RegimenBalanceAction::RegimenBalanceSaturation(
            regimen_balance_value,
        )),
        2 => Some(RegimenBalanceAction::RegimenBalanceOrigin),
        3 | 4 => {
            let [regimen_red, regimen_green, regimen_blue, regimen_byte] =
                regimen_balance_input.to_le_bytes();
            if regimen_byte != 0 {
                return None;
            }
            Some(RegimenBalanceAction::RegimenBalancePick {
                regimen_sample: [regimen_red, regimen_green, regimen_blue],
                regimen_balance_white: regimen_balance_code == 4,
            })
        }
        _ => None,
    }
}

pub(super) fn regimen_color_parse(
    regimen_color_code: u32,
    regimen_color_value: f64,
) -> Option<RegimenColorAction> {
    if regimen_color_code <= 8 && !regimen_color_value.is_finite() {
        return None;
    }
    match regimen_color_code {
        0 => Some(RegimenColorAction::RegimenColorExposure(
            regimen_color_value,
        )),
        1 => Some(RegimenColorAction::RegimenColorBrightness(
            regimen_color_value,
        )),
        2 => Some(RegimenColorAction::RegimenColorContrast(
            regimen_color_value,
        )),
        3 => Some(RegimenColorAction::RegimenColorSaturation(
            regimen_color_value,
        )),
        4..=8 => Some(RegimenColorAction::RegimenColorGamma(
            (regimen_color_code - 4) as usize,
            regimen_color_value,
        )),
        9 => Some(RegimenColorAction::RegimenGammaOrigin),
        _ => None,
    }
}

fn regimen_channel_parse(regimen_curve_channel: u32) -> Option<RegimenChannel> {
    match regimen_curve_channel {
        0 => Some(RegimenChannel::RegimenChannelMaster),
        1 => Some(RegimenChannel::RegimenChannelRed),
        2 => Some(RegimenChannel::RegimenChannelGreen),
        3 => Some(RegimenChannel::RegimenChannelBlue),
        _ => None,
    }
}

pub(super) fn regimen_curve_parse(
    regimen_curve_action: u32,
    regimen_curve_channel: u32,
    regimen_point_marker: Option<[u8; 16]>,
    regimen_point_input: f64,
    regimen_point_output: f64,
) -> Option<RegimenColorAction> {
    match regimen_curve_action {
        0 => Some(RegimenColorAction::RegimenCurveSelection(
            regimen_channel_parse(regimen_curve_channel)?,
        )),
        1 | 2 => {
            if !regimen_point_input.is_finite() || !regimen_point_output.is_finite() {
                return None;
            }
            let regimen_point_id = regimen_point_marker?;
            Some(if regimen_curve_action == 1 {
                RegimenColorAction::RegimenCurveInsertion {
                    regimen_point_id,
                    regimen_point_input,
                    regimen_point_output,
                }
            } else {
                RegimenColorAction::RegimenCurveMovement {
                    regimen_point_id,
                    regimen_point_input,
                    regimen_point_output,
                }
            })
        }
        3 => Some(RegimenColorAction::RegimenCurveRemoval(
            regimen_point_marker?,
        )),
        4 => Some(RegimenColorAction::RegimenCurveClearance),
        5 => Some(RegimenColorAction::RegimenCurveOrigin),
        _ => None,
    }
}

pub(super) fn regimen_refusal_build() -> Result<RegimenVerdict, String> {
    Ok(RegimenVerdict {
        regimen_standing_kind: RegimenStanding::RegimenStandingParity,
        regimen_refusal_kind: Some(RegimenRefusal::RegimenRefusalInput),
        regimen_point_marker: None,
    })
}
