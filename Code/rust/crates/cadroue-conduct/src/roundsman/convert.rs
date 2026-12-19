use alloc::vec::Vec;

use cadroue_workbench::roundsman::contract::{
    RoundsmanDenial, RoundsmanFeature, RoundsmanGroup, RoundsmanLocation, RoundsmanReading,
    RoundsmanState,
};

use crate::roundsman::contract::{
    RoundsmanFilterItem, RoundsmanReadingItem, RoundsmanReadingSink, RoundsmanRowItem,
};

pub(super) const fn roundsman_denial_convert(roundsman_denial: RoundsmanDenial) -> u8 {
    match roundsman_denial {
        RoundsmanDenial::RoundsmanDenialExhaustion => 2,
        RoundsmanDenial::RoundsmanDenialWorker => 3,
    }
}

const fn roundsman_group_convert(roundsman_group: RoundsmanGroup) -> u8 {
    match roundsman_group {
        RoundsmanGroup::RoundsmanGroupVideo => 0,
        RoundsmanGroup::RoundsmanGroupAudio => 1,
    }
}

const fn roundsman_feature_convert(roundsman_feature: RoundsmanFeature) -> u8 {
    match roundsman_feature {
        RoundsmanFeature::RoundsmanBrightness => 0,
        RoundsmanFeature::RoundsmanContrast => 1,
        RoundsmanFeature::RoundsmanGamma => 2,
        RoundsmanFeature::RoundsmanSaturation => 3,
        RoundsmanFeature::RoundsmanExposure => 4,
        RoundsmanFeature::RoundsmanCurve => 5,
        RoundsmanFeature::RoundsmanBalance => 6,
        RoundsmanFeature::RoundsmanBalanceManual => 7,
        RoundsmanFeature::RoundsmanCrop => 8,
        RoundsmanFeature::RoundsmanRotation => 9,
        RoundsmanFeature::RoundsmanFlip => 10,
        RoundsmanFeature::RoundsmanScale => 11,
        RoundsmanFeature::RoundsmanVolume => 12,
        RoundsmanFeature::RoundsmanLoudness => 13,
        RoundsmanFeature::RoundsmanDynamics => 14,
        RoundsmanFeature::RoundsmanEqualizer => 15,
        RoundsmanFeature::RoundsmanHighpass => 16,
        RoundsmanFeature::RoundsmanLowpass => 17,
        RoundsmanFeature::RoundsmanNoise => 18,
    }
}

const fn roundsman_state_convert(roundsman_state: RoundsmanState) -> u8 {
    match roundsman_state {
        RoundsmanState::RoundsmanStateProbe => 0,
        RoundsmanState::RoundsmanStateReadiness => 1,
        RoundsmanState::RoundsmanStateAbsence => 2,
    }
}

fn roundsman_location_convert(roundsman_location: &RoundsmanLocation) -> (u8, *const u8, usize) {
    match roundsman_location {
        RoundsmanLocation::RoundsmanLocationFolder(roundsman_folder) => {
            (0, roundsman_folder.as_ptr(), roundsman_folder.len())
        }
        RoundsmanLocation::RoundsmanLocationSearch => (1, "".as_ptr(), 0),
    }
}

pub(super) unsafe fn roundsman_reading_send(
    roundsman_reading: Option<RoundsmanReading>,
    roundsman_context: isize,
    roundsman_sink: RoundsmanReadingSink,
) -> u8 {
    let Some(roundsman_reading) = roundsman_reading else {
        return 1;
    };
    let roundsman_filters: Vec<RoundsmanFilterItem> = roundsman_reading
        .roundsman_reading_finding
        .roundsman_finding_rows
        .iter()
        .flat_map(|roundsman_row| roundsman_row.roundsman_row_filters.iter())
        .map(|roundsman_filter_name| RoundsmanFilterItem {
            roundsman_filter_byte: roundsman_filter_name.as_ptr(),
            roundsman_filter_length: roundsman_filter_name.len(),
        })
        .collect();
    let mut roundsman_filter_rest = roundsman_filters.as_slice();
    let roundsman_rows: Vec<RoundsmanRowItem> = roundsman_reading
        .roundsman_reading_finding
        .roundsman_finding_rows
        .iter()
        .map(|roundsman_row| {
            let roundsman_count = roundsman_row.roundsman_row_filters.len();
            let roundsman_slice;
            (roundsman_slice, roundsman_filter_rest) = roundsman_filter_rest
                .split_at_checked(roundsman_count)
                .unwrap_or((&[], &[]));
            RoundsmanRowItem {
                roundsman_row_feature: roundsman_feature_convert(
                    roundsman_row.roundsman_row_feature,
                ),
                roundsman_row_group: roundsman_group_convert(roundsman_row.roundsman_row_group),
                roundsman_row_state: roundsman_state_convert(roundsman_row.roundsman_row_state),
                roundsman_filter_pointer: roundsman_slice.as_ptr(),
                roundsman_row_count: roundsman_slice.len(),
            }
        })
        .collect();
    let roundsman_revision_presence =
        u8::from(roundsman_reading.roundsman_reading_revision.is_some());
    let roundsman_revision = roundsman_reading
        .roundsman_reading_revision
        .as_deref()
        .unwrap_or("");
    let (roundsman_location_kind, roundsman_location_byte, roundsman_location_length) =
        roundsman_location_convert(&roundsman_reading.roundsman_reading_location);
    let roundsman_item = RoundsmanReadingItem {
        roundsman_revision_presence,
        roundsman_revision_byte: roundsman_revision.as_ptr(),
        roundsman_revision_length: roundsman_revision.len(),
        roundsman_location_kind,
        roundsman_location_byte,
        roundsman_location_length,
        roundsman_shortfall: roundsman_reading
            .roundsman_reading_finding
            .roundsman_finding_shortfall,
        roundsman_row_pointer: roundsman_rows.as_ptr(),
        roundsman_reading_count: roundsman_rows.len(),
    };
    unsafe { roundsman_sink(roundsman_context, &roundsman_item) };
    1
}
