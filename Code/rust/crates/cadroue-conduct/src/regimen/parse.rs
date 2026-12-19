use cadroue_workbench::regimen::contract::{
    CropboxBounds, CropboxGesture, RegimenFlag, RegimenOption, RegimenSection, RegimenSlot,
    RegimenTurn,
};

fn regimen_digits_check(regimen_input: &str) -> bool {
    !regimen_input.is_empty()
        && regimen_input
            .bytes()
            .all(|regimen_byte| regimen_byte.is_ascii_digit())
}

fn regimen_inset_parse(regimen_input_value: &str) -> Option<u32> {
    let regimen_input = regimen_input_value.trim();
    if !regimen_digits_check(regimen_input) {
        return None;
    }
    regimen_input.parse::<u32>().ok()
}

pub(super) fn regimen_inset_read(
    regimen_slot_code: u32,
    regimen_input_value: &str,
) -> Option<(RegimenSlot, u32)> {
    Some((
        regimen_slot_parse(regimen_slot_code)?,
        regimen_inset_parse(regimen_input_value)?,
    ))
}

pub(super) fn regimen_ratio_read(
    regimen_width_value: &str,
    regimen_height_value: &str,
) -> Option<(u32, u32)> {
    let regimen_width_input = regimen_width_value.trim();
    let regimen_height_input = regimen_height_value.trim();
    if regimen_width_input.is_empty() {
        return None;
    }
    let (regimen_first_input, regimen_second_input) = if regimen_height_input.is_empty() {
        match regimen_width_input.split_once(':') {
            Some((regimen_left_input, regimen_right_input)) => {
                (regimen_left_input.trim(), regimen_right_input.trim())
            }
            None => (regimen_width_input, "1"),
        }
    } else {
        (regimen_width_input, regimen_height_input)
    };
    let (regimen_width_units, regimen_width_scale) = regimen_decimal_parse(regimen_first_input)?;
    let (regimen_height_units, regimen_height_scale) = regimen_decimal_parse(regimen_second_input)?;
    if regimen_width_units == 0 || regimen_height_units == 0 {
        return None;
    }
    let regimen_width =
        u32::try_from(regimen_width_units.checked_mul(regimen_height_scale)?).ok()?;
    let regimen_height =
        u32::try_from(regimen_height_units.checked_mul(regimen_width_scale)?).ok()?;
    Some((regimen_width, regimen_height))
}

fn regimen_decimal_parse(regimen_input: &str) -> Option<(u64, u64)> {
    let (regimen_whole_input, regimen_fraction_input) = match regimen_input.split_once('.') {
        Some((regimen_left_input, regimen_right_input)) => {
            (regimen_left_input, Some(regimen_right_input))
        }
        None => (regimen_input, None),
    };
    if !regimen_digits_check(regimen_whole_input) {
        return None;
    }
    let mut regimen_units = regimen_whole_input.parse::<u64>().ok()?;
    let mut regimen_scale = 1u64;
    if let Some(regimen_fraction_input) = regimen_fraction_input {
        if regimen_fraction_input.len() > 6 || !regimen_digits_check(regimen_fraction_input) {
            return None;
        }
        for regimen_byte in regimen_fraction_input.bytes() {
            regimen_scale = regimen_scale.checked_mul(10)?;
            regimen_units = regimen_units
                .checked_mul(10)?
                .checked_add(u64::from(regimen_byte - b'0'))?;
        }
    }
    Some((regimen_units, regimen_scale))
}

pub(super) fn regimen_section_parse(regimen_section_code: u32) -> Option<RegimenSection> {
    match regimen_section_code {
        0 => Some(RegimenSection::RegimenSectionCrop),
        1 => Some(RegimenSection::RegimenSectionSkip),
        2 => Some(RegimenSection::RegimenSectionBalance),
        3 => Some(RegimenSection::RegimenSectionExposure),
        4 => Some(RegimenSection::RegimenSectionBrightness),
        5 => Some(RegimenSection::RegimenSectionContrast),
        6 => Some(RegimenSection::RegimenSectionGamma),
        7 => Some(RegimenSection::RegimenSectionSaturation),
        8 => Some(RegimenSection::RegimenSectionCurve),
        _ => None,
    }
}

fn regimen_slot_parse(regimen_slot_code: u32) -> Option<RegimenSlot> {
    match regimen_slot_code {
        0 => Some(RegimenSlot::RegimenLeftSlot),
        1 => Some(RegimenSlot::RegimenTopSlot),
        2 => Some(RegimenSlot::RegimenRightSlot),
        3 => Some(RegimenSlot::RegimenBottomSlot),
        _ => None,
    }
}

pub(super) fn regimen_option_parse(
    regimen_option_code: u32,
    regimen_first_value: u32,
) -> Option<RegimenOption> {
    match regimen_option_code {
        2 => Some(RegimenOption::RegimenOptionTurn(
            match regimen_first_value {
                0 => RegimenTurn::RegimenTurnAbsence,
                1 => RegimenTurn::RegimenTurnQuarter,
                2 => RegimenTurn::RegimenTurnHalf,
                3 => RegimenTurn::RegimenTurnReverse,
                _ => return None,
            },
        )),
        3 => Some(RegimenOption::RegimenOptionOrigin),
        _ => None,
    }
}

pub(super) fn regimen_flag_parse(regimen_flag_code: u32) -> Option<RegimenFlag> {
    match regimen_flag_code {
        0 => Some(RegimenFlag::RegimenFlagFixation),
        1 => Some(RegimenFlag::RegimenFlagTolerance),
        2 => Some(RegimenFlag::RegimenHorizontalFlag),
        3 => Some(RegimenFlag::RegimenVerticalFlag),
        _ => None,
    }
}

pub(super) fn regimen_crop_build(regimen_crop_values: [i32; 7]) -> Option<CropboxGesture> {
    let [
        regimen_crop_abscissa,
        regimen_crop_ordinate,
        regimen_crop_width,
        regimen_crop_height,
        regimen_crop_axis,
        regimen_horizontal_anchor,
        regimen_vertical_anchor,
    ] = regimen_crop_values;
    if regimen_crop_width <= 0 || regimen_crop_height <= 0 {
        return None;
    }
    Some(CropboxGesture {
        cropbox_gesture_bounds: CropboxBounds {
            cropbox_bound_abscissa: regimen_crop_abscissa,
            cropbox_bound_ordinate: regimen_crop_ordinate,
            cropbox_bound_width: regimen_crop_width,
            cropbox_bound_height: regimen_crop_height,
        },
        cropbox_gesture_axis: regimen_crop_axis,
        cropbox_horizontal_anchor: regimen_horizontal_anchor,
        cropbox_vertical_anchor: regimen_vertical_anchor,
    })
}
