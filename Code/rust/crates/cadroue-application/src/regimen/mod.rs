pub mod contract;

use alloc::{sync::Arc, vec::Vec};

use cadroue_domain::notary::contract::{NotaryFrameOrder, NotaryFrameTiming};
use cadroue_domain::supply::DomainSupply;

use self::contract::{RegimenBalanceMethod, RegimenContract, RegimenFrameOrder, RegimenHistogram};

#[derive(Clone)]
pub struct RegimenEntrance {
    regimen_supply: Arc<DomainSupply>,
}

impl RegimenEntrance {
    pub(crate) fn regimen_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        Self {
            regimen_supply: domain_supply,
        }
    }
}

impl RegimenContract for RegimenEntrance {
    fn regimen_sample_read(
        &self,
        regimen_sample_order: &RegimenFrameOrder<'_>,
        regimen_sample_method: RegimenBalanceMethod,
        regimen_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Option<[u8; 3]> {
        if matches!(
            regimen_sample_method,
            RegimenBalanceMethod::RegimenBalanceManual
        ) != regimen_sample_order.regimen_frame_region.is_some()
        {
            return None;
        }
        let regimen_frame_order = regimen_order_build(regimen_sample_order);
        let mut regimen_sample = RegimenSample::default();
        let regimen_flag = self.regimen_supply.notary_frame_port.notary_frame_read(
            &regimen_frame_order,
            &mut |regimen_chunk| regimen_sample_update(&mut regimen_sample, regimen_chunk),
            regimen_cancellation,
        );
        if !regimen_flag {
            return None;
        }
        regimen_sample_read(&regimen_sample, regimen_sample_method)
    }

    fn regimen_histogram_read(
        &self,
        regimen_sample_order: &RegimenFrameOrder<'_>,
        regimen_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Option<RegimenHistogram> {
        let regimen_frame_order = regimen_order_build(regimen_sample_order);
        let mut regimen_accumulator = RegimenHistogramAccumulator::default();
        let regimen_flag = self.regimen_supply.notary_frame_port.notary_frame_read(
            &regimen_frame_order,
            &mut |regimen_chunk| regimen_histogram_update(&mut regimen_accumulator, regimen_chunk),
            regimen_cancellation,
        );
        if !regimen_flag {
            return None;
        }
        regimen_histogram_read(regimen_accumulator)
    }
}

fn regimen_order_build<'frame>(
    regimen_order: &RegimenFrameOrder<'frame>,
) -> NotaryFrameOrder<'frame> {
    NotaryFrameOrder {
        notary_frame_encoder: regimen_order.regimen_frame_encoder,
        notary_frame_source: regimen_order.regimen_frame_source,
        notary_frame_cursor: regimen_order.regimen_frame_cursor,
        notary_frame_region: regimen_order.regimen_frame_region,
        notary_frame_timing: NotaryFrameTiming {
            notary_frame_slice: regimen_order.regimen_frame_timing.regimen_frame_slice,
            notary_frame_timeout: regimen_order.regimen_frame_timing.regimen_frame_timeout,
            notary_frame_drain: regimen_order.regimen_frame_timing.regimen_frame_drain,
        },
    }
}

struct RegimenSample {
    regimen_sample_channels: [[u64; 256]; 3],
    regimen_sample_remainder: Vec<u8>,
}

impl Default for RegimenSample {
    fn default() -> Self {
        Self {
            regimen_sample_channels: [[0; 256]; 3],
            regimen_sample_remainder: Vec::new(),
        }
    }
}

struct RegimenHistogramAccumulator {
    regimen_histogram_master: [u32; 256],
    regimen_histogram_red: [u32; 256],
    regimen_histogram_green: [u32; 256],
    regimen_histogram_blue: [u32; 256],
    regimen_pixel_count: u64,
    regimen_remainder: Vec<u8>,
}

impl Default for RegimenHistogramAccumulator {
    fn default() -> Self {
        Self {
            regimen_histogram_master: [0; 256],
            regimen_histogram_red: [0; 256],
            regimen_histogram_green: [0; 256],
            regimen_histogram_blue: [0; 256],
            regimen_pixel_count: 0,
            regimen_remainder: Vec::new(),
        }
    }
}

fn regimen_pixels_scan(
    regimen_remainder: &mut Vec<u8>,
    regimen_chunk: &[u8],
    mut regimen_action: impl FnMut(u8, u8, u8),
) {
    regimen_remainder.extend_from_slice(regimen_chunk);
    let mut regimen_pixels = regimen_remainder.chunks_exact(4);
    for regimen_pixel in regimen_pixels.by_ref() {
        if let &[regimen_red, regimen_green, regimen_blue, regimen_alpha] = regimen_pixel
            && regimen_alpha != 0
        {
            regimen_action(regimen_red, regimen_green, regimen_blue);
        }
    }
    let regimen_count = regimen_remainder.len() - regimen_pixels.remainder().len();
    regimen_remainder.drain(..regimen_count);
}

fn regimen_sample_update(regimen_sample: &mut RegimenSample, regimen_sample_chunk: &[u8]) {
    regimen_pixels_scan(
        &mut regimen_sample.regimen_sample_remainder,
        regimen_sample_chunk,
        |regimen_red, regimen_green, regimen_blue| {
            for (regimen_channel, regimen_value) in regimen_sample
                .regimen_sample_channels
                .iter_mut()
                .zip([regimen_red, regimen_green, regimen_blue])
            {
                if let Some(regimen_bin) = regimen_channel.get_mut(usize::from(regimen_value)) {
                    *regimen_bin += 1;
                }
            }
        },
    );
}

fn regimen_sample_read(
    regimen_sample: &RegimenSample,
    regimen_sample_method: RegimenBalanceMethod,
) -> Option<[u8; 3]> {
    if !regimen_sample.regimen_sample_remainder.is_empty() {
        return None;
    }
    let [regimen_red, regimen_green, regimen_blue] = &regimen_sample.regimen_sample_channels;
    Some([
        regimen_channel_read(regimen_red, regimen_sample_method)?,
        regimen_channel_read(regimen_green, regimen_sample_method)?,
        regimen_channel_read(regimen_blue, regimen_sample_method)?,
    ])
}

fn regimen_channel_read(
    regimen_channel: &[u64; 256],
    regimen_sample_method: RegimenBalanceMethod,
) -> Option<u8> {
    let regimen_count = regimen_channel.iter().sum::<u64>();
    let (regimen_lower_value, regimen_upper_value) = match regimen_sample_method {
        RegimenBalanceMethod::RegimenBalanceAverage => {
            let regimen_total = regimen_channel
                .iter()
                .enumerate()
                .map(|(regimen_sample_index, regimen_sample_weight)| {
                    regimen_sample_index as u64 * regimen_sample_weight
                })
                .sum::<u64>();
            return regimen_channel_resolve(regimen_total, regimen_count);
        }
        RegimenBalanceMethod::RegimenBalanceExtremum => (
            regimen_channel_seek(regimen_channel, 0)?,
            regimen_channel_seek(regimen_channel, regimen_count.saturating_sub(1))?,
        ),
        RegimenBalanceMethod::RegimenBalanceMedian | RegimenBalanceMethod::RegimenBalanceManual => {
            (
                regimen_channel_seek(regimen_channel, regimen_count.saturating_sub(1) / 2)?,
                regimen_channel_seek(regimen_channel, regimen_count / 2)?,
            )
        }
    };
    regimen_channel_resolve(u64::from(regimen_lower_value + regimen_upper_value), 2)
}

fn regimen_channel_resolve(regimen_total: u64, regimen_count: u64) -> Option<u8> {
    let regimen_value = regimen_total.checked_div(regimen_count)?;
    let regimen_remainder = regimen_total.checked_rem(regimen_count)?;
    let regimen_upper_value = regimen_count - regimen_remainder;
    let regimen_flag = regimen_remainder > regimen_upper_value
        || (regimen_remainder == regimen_upper_value && regimen_value % 2 == 1);
    u8::try_from(regimen_value + u64::from(regimen_flag)).ok()
}

fn regimen_channel_seek(
    regimen_channel: &[u64; 256],
    mut regimen_sample_threshold: u64,
) -> Option<u16> {
    for (regimen_sample_index, regimen_sample_weight) in regimen_channel.iter().enumerate() {
        if regimen_sample_threshold < *regimen_sample_weight {
            return u16::try_from(regimen_sample_index).ok();
        }
        regimen_sample_threshold -= regimen_sample_weight;
    }
    None
}

fn regimen_histogram_read(
    regimen_accumulator: RegimenHistogramAccumulator,
) -> Option<RegimenHistogram> {
    if !regimen_accumulator.regimen_remainder.is_empty()
        || regimen_accumulator.regimen_pixel_count == 0
    {
        return None;
    }
    Some(RegimenHistogram {
        regimen_histogram_master: regimen_accumulator.regimen_histogram_master,
        regimen_histogram_red: regimen_accumulator.regimen_histogram_red,
        regimen_histogram_green: regimen_accumulator.regimen_histogram_green,
        regimen_histogram_blue: regimen_accumulator.regimen_histogram_blue,
    })
}

fn regimen_histogram_update(
    regimen_accumulator: &mut RegimenHistogramAccumulator,
    regimen_chunk: &[u8],
) {
    regimen_pixels_scan(
        &mut regimen_accumulator.regimen_remainder,
        regimen_chunk,
        |regimen_red, regimen_green, regimen_blue| {
            let regimen_luminance = ((0.2126 * f64::from(regimen_red)
                + 0.7152 * f64::from(regimen_green)
                + 0.0722 * f64::from(regimen_blue)
                + 0.5) as usize)
                .min(255);
            for (regimen_bins, regimen_index) in [
                (
                    &mut regimen_accumulator.regimen_histogram_master,
                    regimen_luminance,
                ),
                (
                    &mut regimen_accumulator.regimen_histogram_red,
                    usize::from(regimen_red),
                ),
                (
                    &mut regimen_accumulator.regimen_histogram_green,
                    usize::from(regimen_green),
                ),
                (
                    &mut regimen_accumulator.regimen_histogram_blue,
                    usize::from(regimen_blue),
                ),
            ] {
                if let Some(regimen_slot) = regimen_bins.get_mut(regimen_index) {
                    *regimen_slot = regimen_slot.saturating_add(1);
                }
            }
            regimen_accumulator.regimen_pixel_count += 1;
        },
    );
}
