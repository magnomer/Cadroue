use alloc::{collections::BTreeSet, vec::Vec};

use cadroue_domain::notary::contract::{
    NOTARY_NANOSECOND_SCALE, NotaryAnchor, NotarySample, NotarySpanReading,
};

const NOTARY_ANCHOR_TOLERANCE: i64 = 1_000_000;

fn notary_number_read(notary_content: &str) -> Option<f64> {
    let notary_value = notary_content.trim().parse::<f64>().ok()?;
    notary_value.is_finite().then_some(notary_value)
}

fn notary_tick_read(notary_content: &str) -> Option<i64> {
    notary_number_read(notary_content)
        .map(|notary_seconds| (notary_seconds * NOTARY_NANOSECOND_SCALE).round() as i64)
}

fn notary_origin_read(notary_content: &str, notary_container_origin: i64) -> i64 {
    notary_content
        .lines()
        .filter_map(|notary_line| {
            notary_line
                .trim()
                .strip_prefix("format,")
                .and_then(|notary_rest| notary_rest.split(',').next())
        })
        .find_map(notary_tick_read)
        .unwrap_or(notary_container_origin)
}

pub(super) fn notary_span_parse(
    notary_content: &str,
    notary_span: (i64, i64),
    notary_container_origin: i64,
) -> NotarySpanReading {
    let notary_origin = notary_origin_read(notary_content, notary_container_origin);
    let mut notary_anchors = BTreeSet::new();
    let mut notary_packets: u64 = 0;
    let mut notary_keyframes: u64 = 0;
    for notary_line in notary_content.lines() {
        let Some(notary_rest) = notary_line.trim().strip_prefix("packet,") else {
            continue;
        };
        let mut notary_fields = notary_rest.split(',');
        let (Some(notary_presentation), Some(notary_decoding), Some(notary_flags)) = (
            notary_fields.next(),
            notary_fields.next(),
            notary_fields.next(),
        ) else {
            continue;
        };
        notary_packets = notary_packets.saturating_add(1);
        if !notary_flags.trim().contains('K') {
            continue;
        }
        let notary_decoding_moment = notary_tick_read(notary_decoding);
        let Some(notary_moment) = notary_tick_read(notary_presentation).or(notary_decoding_moment)
        else {
            continue;
        };
        notary_keyframes = notary_keyframes.saturating_add(1);
        let Some(notary_presentation) = notary_moment.checked_sub(notary_origin) else {
            continue;
        };
        let Some(notary_upper_limit) = notary_presentation.checked_add(NOTARY_ANCHOR_TOLERANCE)
        else {
            continue;
        };
        let Some(notary_lower_limit) = notary_presentation.checked_sub(NOTARY_ANCHOR_TOLERANCE)
        else {
            continue;
        };
        if notary_presentation < 0
            || notary_upper_limit < notary_span.0
            || notary_lower_limit > notary_span.1
        {
            continue;
        }
        notary_anchors.insert(notary_presentation);
    }
    let notary_span_anchors = notary_anchors
        .into_iter()
        .map(|notary_presentation| NotaryAnchor {
            notary_anchor_presentation: notary_presentation,
        })
        .collect();
    NotarySpanReading {
        notary_span_anchors,
        notary_span_packets: notary_packets,
        notary_span_keyframes: notary_keyframes,
    }
}

pub(super) fn notary_damage_parse(notary_content: &str) -> Vec<NotarySample> {
    let mut notary_samples = Vec::new();
    for notary_line in notary_content.lines() {
        let mut notary_fields = notary_line.split(',');
        let (
            Some(notary_presentation),
            Some(notary_decoding),
            Some(notary_duration),
            Some(notary_flags),
        ) = (
            notary_fields.next(),
            notary_fields.next(),
            notary_fields.next(),
            notary_fields.next(),
        )
        else {
            continue;
        };
        let notary_flags = notary_flags.trim();
        if notary_flags.contains(['C', 'c']) {
            notary_samples.push(NotarySample {
                notary_sample_origin: None,
                notary_sample_length: 0.0,
                notary_sample_damage: true,
            });
            continue;
        }
        let Some(notary_origin) =
            notary_number_read(notary_presentation).or_else(|| notary_number_read(notary_decoding))
        else {
            continue;
        };
        let notary_length = notary_number_read(notary_duration)
            .map(|notary_value| notary_value.max(0.0))
            .unwrap_or(0.0);
        notary_samples.push(NotarySample {
            notary_sample_origin: Some(notary_origin),
            notary_sample_length: notary_length,
            notary_sample_damage: false,
        });
    }
    notary_samples
}
