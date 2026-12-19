use core::str::FromStr;

use cadroue_domain::notary::contract::{NotaryRatio, NotaryRefusal, NotaryStream};

use super::verdict;

const NOTARY_ABSENCE: [&str; 2] = ["N/A", "unknown"];

pub(super) fn notary_present_read<Element>(
    notary_value: Option<Option<Element>>,
    notary_stream_index: Option<u32>,
    notary_field: &str,
) -> Result<Option<Element>, NotaryRefusal> {
    match notary_value {
        None => Ok(None),
        Some(None) => Err(notary_response_build(
            notary_stream_index,
            notary_field,
            "the response holds a present null",
        )),
        Some(Some(notary_item)) => Ok(Some(notary_item)),
    }
}

fn notary_content_read<'reading>(
    notary_content: &'reading Option<Option<String>>,
    notary_stream_index: Option<u32>,
    notary_field: &str,
) -> Result<Option<&'reading str>, NotaryRefusal> {
    let Some(notary_string) = notary_present_read(
        notary_content.as_ref().map(Option::as_deref),
        notary_stream_index,
        notary_field,
    )?
    else {
        return Ok(None);
    };
    verdict::notary_field_check(notary_string, notary_stream_index, notary_field)?;
    let notary_string = notary_string.trim();
    if notary_string.is_empty() || NOTARY_ABSENCE.contains(&notary_string) {
        return Ok(None);
    }
    Ok(Some(notary_string))
}

pub(super) fn notary_duration_check(
    notary_value: Option<i64>,
    notary_stream_index: Option<u32>,
    notary_field: &str,
    notary_message: &str,
) -> Result<Option<i64>, NotaryRefusal> {
    match notary_value {
        Some(notary_number) if notary_number < 0 => Err(notary_response_build(
            notary_stream_index,
            notary_field,
            notary_message,
        )),
        notary_number => Ok(notary_number),
    }
}

fn notary_unsigned_parse<Number: FromStr>(
    notary_digits: &str,
    notary_stream_index: Option<u32>,
    notary_field: &str,
    notary_invalid: &str,
    notary_overflow: &str,
) -> Result<Number, NotaryRefusal> {
    let notary_digits = notary_digits.trim();
    if notary_digits.is_empty()
        || !notary_digits
            .bytes()
            .all(|notary_byte| notary_byte.is_ascii_digit())
    {
        return Err(notary_response_build(
            notary_stream_index,
            notary_field,
            notary_invalid,
        ));
    }
    notary_digits
        .parse::<Number>()
        .map_err(|_| notary_response_build(notary_stream_index, notary_field, notary_overflow))
}

pub(super) fn notary_index_read(notary_index: Option<Option<i64>>) -> Result<u32, NotaryRefusal> {
    let Some(notary_index) = notary_present_read(notary_index, None, "index")? else {
        return Err(notary_response_build(
            None,
            "index",
            "a stream holds no index",
        ));
    };
    u32::try_from(notary_index).map_err(|_| {
        notary_response_build(
            None,
            "index",
            "the stream index is outside the accepted range",
        )
    })
}

pub(super) fn notary_extent_read(
    notary_extent: Option<Option<i64>>,
    notary_stream_index: Option<u32>,
    notary_field: &str,
) -> Result<Option<u32>, NotaryRefusal> {
    match notary_present_read(notary_extent, notary_stream_index, notary_field)? {
        None | Some(0) => Ok(None),
        Some(notary_number) if notary_number < 0 => Err(notary_response_build(
            notary_stream_index,
            notary_field,
            "the fact is negative",
        )),
        Some(notary_number) => u32::try_from(notary_number).map(Some).map_err(|_| {
            notary_response_build(
                notary_stream_index,
                notary_field,
                "the fact is outside the accepted range",
            )
        }),
    }
}

pub(super) fn notary_count_read(
    notary_count: &Option<Option<String>>,
    notary_stream_index: Option<u32>,
    notary_field: &str,
) -> Result<Option<u32>, NotaryRefusal> {
    let Some(notary_count) = notary_content_read(notary_count, notary_stream_index, notary_field)?
    else {
        return Ok(None);
    };
    match notary_unsigned_parse::<u32>(
        notary_count,
        notary_stream_index,
        notary_field,
        "the count is no decimal integer",
        "the count is outside the accepted range",
    )? {
        0 => Ok(None),
        notary_count => Ok(Some(notary_count)),
    }
}

pub(super) fn notary_bitrate_read(
    notary_bitrate: &Option<Option<String>>,
    notary_stream_index: Option<u32>,
    notary_field: &str,
) -> Result<Option<u64>, NotaryRefusal> {
    let Some(notary_digits) =
        notary_content_read(notary_bitrate, notary_stream_index, notary_field)?
    else {
        return Ok(None);
    };
    match notary_unsigned_parse::<u64>(
        notary_digits,
        notary_stream_index,
        notary_field,
        "the bitrate is no decimal integer",
        "the bitrate is outside the accepted range",
    )? {
        0 => Ok(None),
        notary_value => Ok(Some(notary_value)),
    }
}

pub(super) fn notary_label_read(
    notary_label: &Option<Option<String>>,
    notary_stream_index: Option<u32>,
    notary_field: &str,
) -> Result<Option<String>, NotaryRefusal> {
    Ok(notary_content_read(notary_label, notary_stream_index, notary_field)?.map(str::to_owned))
}

pub(super) fn notary_kind_read(
    notary_kind: &Option<Option<String>>,
    notary_stream_index: Option<u32>,
) -> Result<Option<NotaryStream>, NotaryRefusal> {
    let Some(notary_kind) = notary_present_read(
        notary_kind.as_ref().map(Option::as_deref),
        notary_stream_index,
        "codec_type",
    )?
    else {
        return Err(notary_response_build(
            notary_stream_index,
            "codec_type",
            "a stream holds no kind",
        ));
    };
    verdict::notary_field_check(notary_kind, notary_stream_index, "codec_type")?;
    match notary_kind {
        "video" => Ok(Some(NotaryStream::NotaryStreamVideo)),
        "audio" => Ok(Some(NotaryStream::NotaryStreamAudio)),
        _ => Ok(None),
    }
}

pub(super) fn notary_rational_read(
    notary_rational_field: &Option<Option<String>>,
    notary_reading_separator: char,
    notary_stream_index: Option<u32>,
    notary_field: &str,
) -> Result<Option<NotaryRatio>, NotaryRefusal> {
    let Some(notary_rational_string) =
        notary_content_read(notary_rational_field, notary_stream_index, notary_field)?
    else {
        return Ok(None);
    };
    let Some((notary_numerator, notary_denominator)) =
        notary_rational_string.split_once(notary_reading_separator)
    else {
        return Err(notary_response_build(
            notary_stream_index,
            notary_field,
            "the fraction holds no separator",
        ));
    };
    let notary_numerator: u32 = notary_unsigned_parse(
        notary_numerator,
        notary_stream_index,
        notary_field,
        "the fraction holds a part that is no decimal integer",
        "the fraction holds a part outside the accepted range",
    )?;
    let notary_denominator: u32 = notary_unsigned_parse(
        notary_denominator,
        notary_stream_index,
        notary_field,
        "the fraction holds a part that is no decimal integer",
        "the fraction holds a part outside the accepted range",
    )?;
    match (notary_numerator, notary_denominator) {
        (0, _) => Ok(None),
        (_, 0) => Err(notary_response_build(
            notary_stream_index,
            notary_field,
            "the fraction holds a zero denominator",
        )),
        (notary_rational_numerator, notary_rational_denominator) => Ok(Some(NotaryRatio {
            notary_rational_numerator,
            notary_rational_denominator,
        })),
    }
}

pub(super) fn notary_duration_read(
    notary_duration: &Option<Option<String>>,
    notary_stream_index: Option<u32>,
    notary_field: &str,
) -> Result<Option<i64>, NotaryRefusal> {
    notary_duration_check(
        notary_decimal_read(notary_duration, notary_stream_index, notary_field)?,
        notary_stream_index,
        notary_field,
        "the duration is negative",
    )
}

pub(super) fn notary_decimal_read(
    notary_decimal: &Option<Option<String>>,
    notary_stream_index: Option<u32>,
    notary_field: &str,
) -> Result<Option<i64>, NotaryRefusal> {
    let Some(notary_decimal) =
        notary_content_read(notary_decimal, notary_stream_index, notary_field)?
    else {
        return Ok(None);
    };
    let (notary_negative_sign, notary_digits) = match notary_decimal.strip_prefix('-') {
        Some(notary_digits) => (true, notary_digits),
        None => (false, notary_decimal),
    };
    let (notary_whole_digits, notary_fraction) =
        notary_digits.split_once('.').unwrap_or((notary_digits, ""));
    let notary_digit_check = |notary_string: &str| {
        notary_string
            .bytes()
            .all(|notary_byte| notary_byte.is_ascii_digit())
    };
    if (notary_whole_digits.is_empty() && notary_fraction.is_empty())
        || !notary_digit_check(notary_whole_digits)
        || !notary_digit_check(notary_fraction)
    {
        return Err(notary_response_build(
            notary_stream_index,
            notary_field,
            "the time is no decimal number",
        ));
    }
    if notary_fraction.len() > 9 {
        return Err(notary_response_build(
            notary_stream_index,
            notary_field,
            "the time carries more than nine fractional digits",
        ));
    }
    let notary_seconds = if notary_whole_digits.is_empty() {
        0_i64
    } else {
        notary_whole_digits.parse::<i64>().map_err(|_| {
            notary_response_build(notary_stream_index, notary_field, "the time overflows")
        })?
    };
    let notary_fraction_value = notary_fraction
        .bytes()
        .take(6)
        .chain(core::iter::repeat(b'0'))
        .take(6)
        .fold(0_i64, |notary_total, notary_byte| {
            notary_total * 10 + i64::from(notary_byte - b'0')
        });
    let Some(notary_microseconds) = notary_seconds
        .checked_mul(1_000_000)
        .and_then(|notary_seconds| notary_seconds.checked_add(notary_fraction_value))
    else {
        return Err(notary_response_build(
            notary_stream_index,
            notary_field,
            "the time overflows",
        ));
    };
    Ok(Some(if notary_negative_sign {
        -notary_microseconds
    } else {
        notary_microseconds
    }))
}

pub(super) fn notary_angle_parse(notary_degrees: f64) -> Option<i32> {
    if !notary_degrees.is_finite() {
        return None;
    }
    let notary_angle = notary_degrees.round();
    if notary_angle < i32::MIN as f64 || notary_angle > i32::MAX as f64 {
        return None;
    }
    Some((notary_angle as i32).rem_euclid(360))
}

pub(super) fn notary_response_build(
    notary_stream_index: Option<u32>,
    notary_field: &str,
    notary_string: &str,
) -> NotaryRefusal {
    NotaryRefusal::NotaryRefusalResponse(verdict::notary_diagnostic_build(
        notary_stream_index,
        Some(notary_field),
        notary_string,
    ))
}
