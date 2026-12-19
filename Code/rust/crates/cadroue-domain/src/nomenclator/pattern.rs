use alloc::{
    borrow::Cow,
    format,
    string::{String, ToString},
};

use super::contract::{CalligrapherRefusal, NomenclatorPattern};
use super::nomenclator_ceiling_check;

fn nomenclator_token_parse(
    nomenclator_word: &str,
    nomenclator_count: Option<u32>,
) -> Option<(&'static str, Option<u32>)> {
    let nomenclator_word = nomenclator_word.trim();
    for nomenclator_operator in ["Backspace", "Delete"] {
        if nomenclator_operator.eq_ignore_ascii_case(nomenclator_word) {
            let nomenclator_number = nomenclator_count.unwrap_or(1);
            return (nomenclator_number > 0)
                .then_some((nomenclator_operator, Some(nomenclator_number)));
        }
    }
    if nomenclator_count.is_some() {
        return None;
    }
    const NOMENCLATOR_MARKERS: [&str; 10] = [
        "Prefix",
        "OriginalName",
        "SectionNumber",
        "SectionName",
        "SectionStart",
        "SectionEnd",
        "SectionDuration",
        "Date",
        "Time",
        "Suffix",
    ];
    NOMENCLATOR_MARKERS
        .iter()
        .copied()
        .find(|nomenclator_marker| nomenclator_marker.eq_ignore_ascii_case(nomenclator_word))
        .map(|nomenclator_name| (nomenclator_name, None))
}

pub(super) fn nomenclator_token_format(
    nomenclator_token: &str,
    nomenclator_count: Option<u32>,
) -> Option<String> {
    let nomenclator_value = nomenclator_token.trim();
    let nomenclator_word = nomenclator_value
        .strip_prefix('{')
        .and_then(|nomenclator_body| nomenclator_body.strip_suffix('}'))
        .unwrap_or(nomenclator_value);
    let (nomenclator_name, nomenclator_count) =
        nomenclator_token_parse(nomenclator_word, nomenclator_count)?;
    Some(match nomenclator_count {
        Some(nomenclator_number) => format!("{{{nomenclator_name}: {nomenclator_number}}}"),
        None => format!("{{{nomenclator_name}}}"),
    })
}

pub(super) fn nomenclator_span_read(
    nomenclator_input: &str,
) -> Option<(&str, &'static str, Option<u32>)> {
    if let Some(nomenclator_body) = nomenclator_input.strip_prefix('{') {
        let (nomenclator_body, nomenclator_rest) = nomenclator_body.split_once('}')?;
        let (nomenclator_word, nomenclator_count) = match nomenclator_body.split_once(':') {
            Some((nomenclator_word, nomenclator_value)) => (
                nomenclator_word,
                Some(nomenclator_value.trim().parse::<u32>().ok()?),
            ),
            None => (nomenclator_body, None),
        };
        let (nomenclator_name, nomenclator_count) =
            nomenclator_token_parse(nomenclator_word, nomenclator_count)?;
        let nomenclator_span =
            nomenclator_input.get(..nomenclator_input.len() - nomenclator_rest.len())?;
        return Some((nomenclator_span, nomenclator_name, nomenclator_count));
    }
    let nomenclator_span = nomenclator_input.split(['{', '}']).next()?;
    (!nomenclator_span.is_empty()).then_some((nomenclator_span, "", None))
}

pub(super) fn nomenclator_pattern_format(
    nomenclator_pattern: &NomenclatorPattern<'_>,
) -> Result<String, CalligrapherRefusal> {
    let mut nomenclator_output = String::new();
    let mut nomenclator_input = nomenclator_pattern.nomenclator_pattern;
    let mut nomenclator_skip = 0usize;
    while !nomenclator_input.is_empty() {
        let (nomenclator_span, nomenclator_word, nomenclator_count) =
            nomenclator_span_read(nomenclator_input)
                .ok_or(CalligrapherRefusal::CalligrapherRefusalToken)?;
        nomenclator_input = nomenclator_input.split_at(nomenclator_span.len()).1;
        if let Some(nomenclator_count) = nomenclator_count {
            if nomenclator_word == "Delete" {
                nomenclator_skip = nomenclator_skip.saturating_add(nomenclator_count as usize);
            } else {
                for _ in 0..nomenclator_count {
                    if nomenclator_output.pop().is_none() {
                        break;
                    }
                }
            }
            continue;
        }
        let nomenclator_part = if nomenclator_word.is_empty() {
            Cow::Borrowed(nomenclator_span)
        } else {
            nomenclator_token_read(nomenclator_pattern, nomenclator_word)
        };
        if nomenclator_skip == 0 {
            nomenclator_output.push_str(&nomenclator_part);
        } else {
            nomenclator_output.extend(nomenclator_part.chars().skip(nomenclator_skip));
            nomenclator_skip = nomenclator_skip.saturating_sub(nomenclator_part.chars().count());
        }
    }
    calligrapher_name_apply(
        &nomenclator_output,
        nomenclator_pattern.nomenclator_source,
        r#"<>:"/\|?*"#,
    )
}

fn nomenclator_token_read<'target>(
    nomenclator_pattern: &NomenclatorPattern<'target>,
    nomenclator_body: &str,
) -> Cow<'target, str> {
    match nomenclator_body {
        "Prefix" => Cow::Borrowed(nomenclator_pattern.nomenclator_prefix),
        "Suffix" => Cow::Borrowed(nomenclator_pattern.nomenclator_suffix),
        "OriginalName" => Cow::Borrowed(nomenclator_pattern.nomenclator_source),
        "SectionNumber" => nomenclator_pattern
            .nomenclator_number
            .map_or(Cow::Borrowed(""), |nomenclator_number| {
                Cow::Owned(nomenclator_number.to_string())
            }),
        "SectionName" => Cow::Borrowed(nomenclator_pattern.nomenclator_name),
        "SectionStart" => nomenclator_pattern
            .nomenclator_origin
            .map_or(Cow::Borrowed(""), |nomenclator_origin| {
                Cow::Owned(nomenclator_time_format(nomenclator_origin))
            }),
        "SectionEnd" => nomenclator_pattern
            .nomenclator_end
            .map_or(Cow::Borrowed(""), |nomenclator_end| {
                Cow::Owned(nomenclator_time_format(nomenclator_end))
            }),
        "SectionDuration" => match (
            nomenclator_pattern.nomenclator_origin,
            nomenclator_pattern.nomenclator_end,
        ) {
            (Some(nomenclator_origin), Some(nomenclator_end)) => Cow::Owned(
                nomenclator_time_format(nomenclator_end.saturating_sub(nomenclator_origin)),
            ),
            _ => Cow::Borrowed(""),
        },
        "Date" => Cow::Owned(nomenclator_date_format(
            nomenclator_pattern.nomenclator_ticks / 864_000_000_000,
        )),
        "Time" => Cow::Owned(nomenclator_time_format(
            (nomenclator_pattern.nomenclator_ticks % 864_000_000_000) as u128 * 100,
        )),
        _ => Cow::Owned(format!("{{{nomenclator_body}}}")),
    }
}

fn nomenclator_time_format(nomenclator_stamp: u128) -> String {
    let nomenclator_time = nomenclator_stamp / 1_000_000;
    format!(
        "{:02}-{:02}-{:02}.{:03}",
        nomenclator_time / 3_600_000,
        nomenclator_time / 60_000 % 60,
        nomenclator_time / 1_000 % 60,
        nomenclator_time % 1_000
    )
}

fn nomenclator_date_format(nomenclator_day: i64) -> String {
    let nomenclator_day = nomenclator_day + 306;
    let nomenclator_cycle = nomenclator_day / 146097;
    let nomenclator_day = nomenclator_day % 146097;
    let nomenclator_year = (nomenclator_day - nomenclator_day / 1460 + nomenclator_day / 36524
        - nomenclator_day / 146096)
        / 365;
    let nomenclator_day =
        nomenclator_day - 365 * nomenclator_year - nomenclator_year / 4 + nomenclator_year / 100;
    let nomenclator_month = (5 * nomenclator_day + 2) / 153;
    let nomenclator_day = nomenclator_day - (153 * nomenclator_month + 2) / 5 + 1;
    let nomenclator_month = (nomenclator_month + 2) % 12 + 1;
    let nomenclator_year =
        nomenclator_cycle * 400 + nomenclator_year + i64::from(nomenclator_month <= 2);
    format!("{nomenclator_year:04}-{nomenclator_month:02}-{nomenclator_day:02}")
}

fn calligrapher_name_apply(
    calligrapher_name: &str,
    calligrapher_name_fallback: &str,
    calligrapher_characters: &str,
) -> Result<String, CalligrapherRefusal> {
    let mut calligrapher_replacement =
        calligrapher_word_apply(calligrapher_name, calligrapher_characters)?;
    if calligrapher_replacement.is_empty() {
        calligrapher_replacement =
            calligrapher_word_apply(calligrapher_name_fallback, calligrapher_characters)?;
    }
    if calligrapher_device_check(&calligrapher_replacement) {
        let calligrapher_dot = calligrapher_replacement
            .find('.')
            .unwrap_or(calligrapher_replacement.len());
        calligrapher_replacement.insert(calligrapher_dot, '_');
    }
    Ok(calligrapher_replacement)
}

fn calligrapher_word_apply(
    calligrapher_word: &str,
    calligrapher_characters: &str,
) -> Result<String, CalligrapherRefusal> {
    nomenclator_ceiling_check(
        calligrapher_word,
        CalligrapherRefusal::CalligrapherRefusalCeiling,
    )?;
    let calligrapher_result: String = calligrapher_word
        .chars()
        .map(|calligrapher_character| {
            if calligrapher_character.is_control()
                || calligrapher_characters.contains(calligrapher_character)
            {
                '_'
            } else {
                calligrapher_character
            }
        })
        .collect();
    let calligrapher_slice = calligrapher_result.trim();
    if calligrapher_slice.len() == calligrapher_result.len() {
        Ok(calligrapher_result)
    } else {
        Ok(String::from(calligrapher_slice))
    }
}

pub(super) fn calligrapher_device_check(calligrapher_name: &str) -> bool {
    let calligrapher_stem = calligrapher_name
        .trim()
        .split('.')
        .next()
        .unwrap_or(calligrapher_name)
        .trim_end_matches(['.', ' ']);
    match calligrapher_stem.as_bytes() {
        calligrapher_bytes @ [_, _, _] => [b"CON", b"PRN", b"AUX", b"NUL"]
            .iter()
            .any(|calligrapher_token| calligrapher_bytes.eq_ignore_ascii_case(*calligrapher_token)),
        [calligrapher_prefix @ .., calligrapher_digit] if calligrapher_prefix.len() == 3 => {
            (calligrapher_prefix.eq_ignore_ascii_case(b"COM")
                || calligrapher_prefix.eq_ignore_ascii_case(b"LPT"))
                && matches!(calligrapher_digit, b'1'..=b'9')
        }
        _ => false,
    }
}
