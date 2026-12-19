use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use crate::notary::contract::NotarySample;
use crate::waybill::contract::{
    MenderIntent, MenderSalvageMode, MenderSpan, PathologistKind, WaybillDossier, WaybillState,
};

const MENDER_GAP_THRESHOLD: f64 = 1.0;

pub(super) fn mender_selection_read(
    mender_intent: &MenderIntent,
    mender_dossiers: &[WaybillDossier],
) -> Vec<WaybillDossier> {
    mender_dossiers
        .iter()
        .filter(|mender_dossier| {
            mender_intent
                .mender_intent_operations
                .iter()
                .any(|mender_operation| {
                    mender_operation.mender_operation_kind == mender_dossier.dossier_kind
                        && mender_operation.mender_operation_repair
                })
        })
        .cloned()
        .collect()
}

pub(super) fn mender_stagnation_check(
    mender_prior_list: &[WaybillDossier],
    mender_current: &[WaybillDossier],
) -> bool {
    let mender_kind_read = |mender_dossiers: &[WaybillDossier]| -> BTreeSet<PathologistKind> {
        mender_dossiers
            .iter()
            .map(|mender_dossier| mender_dossier.dossier_kind)
            .collect()
    };
    mender_kind_read(mender_prior_list) == mender_kind_read(mender_current)
}

pub(super) fn mender_validation_resolve(
    mender_source_video: bool,
    mender_output_video: Option<bool>,
    mender_verification_flag: bool,
    mender_slice_flag: bool,
) -> WaybillState {
    let Some(mender_has_video) = mender_output_video else {
        return WaybillState::WaybillUnresolvedState;
    };
    if mender_source_video && !mender_has_video {
        return WaybillState::WaybillStateBlockage;
    }
    if mender_slice_flag {
        return WaybillState::WaybillUnresolvedState;
    }
    if !mender_verification_flag {
        return WaybillState::WaybillPartialState;
    }
    WaybillState::WaybillStateCompletion
}

pub(super) fn mender_salvage_check(mender_intent: &MenderIntent) -> bool {
    mender_intent.mender_intent_salvage.mender_salvage_activity
}

fn mender_span_append(mender_window: &mut Option<(f64, f64)>, mender_spans: &mut Vec<MenderSpan>) {
    if let Some((mender_origin, mender_end)) = mender_window.take()
        && mender_end > mender_origin
    {
        mender_spans.push(MenderSpan {
            mender_span_origin: mender_origin,
            mender_span_end: mender_end,
        });
    }
}

pub(super) fn mender_span_resolve(mender_packets: &[NotarySample]) -> Vec<MenderSpan> {
    let mut mender_spans = Vec::new();
    let mut mender_window: Option<(f64, f64)> = None;

    for mender_packet in mender_packets {
        if mender_packet.notary_sample_damage {
            mender_span_append(&mut mender_window, &mut mender_spans);
            continue;
        }

        let Some(mender_time) = mender_packet.notary_sample_origin else {
            continue;
        };
        if !mender_time.is_finite() {
            continue;
        }

        let mender_length = if mender_packet.notary_sample_length.is_finite()
            && mender_packet.notary_sample_length > 0.0
        {
            mender_packet.notary_sample_length
        } else {
            0.0
        };

        if let Some((mender_origin, mender_end)) = mender_window
            && mender_time - mender_end <= MENDER_GAP_THRESHOLD
        {
            mender_window = Some((mender_origin, mender_end.max(mender_time + mender_length)));
        } else {
            mender_span_append(&mut mender_window, &mut mender_spans);
            let mender_origin = mender_time.max(0.0);
            mender_window = Some((mender_origin, mender_origin + mender_length));
        }
    }

    mender_span_append(&mut mender_window, &mut mender_spans);
    mender_spans
}

pub(super) fn mender_salvage_select(
    mender_spans: &[MenderSpan],
    mender_mode: MenderSalvageMode,
) -> Vec<MenderSpan> {
    let (Some(mender_head), Some(mender_tail)) = (mender_spans.first(), mender_spans.last()) else {
        return Vec::new();
    };
    match mender_mode {
        MenderSalvageMode::MenderSalvageReassembly => {
            alloc::vec![MenderSpan {
                mender_span_origin: mender_head.mender_span_origin,
                mender_span_end: mender_tail.mender_span_end,
            }]
        }
        MenderSalvageMode::MenderSalvageSeparation => mender_spans.to_vec(),
    }
}
