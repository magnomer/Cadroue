use alloc::{string::String, vec::Vec};

use crate::forge::contract::job_process::{JobProcessAdjustment, JobProcessTone, JobProcessTurn};
use crate::notary::contract::NotaryPresence;
use crate::waybill::contract::{
    COLORIST_BASELINE_POINTS, ColoristEffects, ColoristStage, FramerIntent, FramerRotation,
    WaybillItem,
};

use super::ForgeVideoEvidence;
use super::forge_pixel;

pub(super) fn forge_adjustment_resolve(
    forge_item: &WaybillItem,
    forge_evidence: &ForgeVideoEvidence,
) -> (Vec<JobProcessAdjustment>, Option<String>, Option<String>) {
    if forge_item
        .waybill_source_media
        .as_ref()
        .is_some_and(|forge_media| {
            forge_media.notary_summary_video != NotaryPresence::NotaryPresenceExistence
        })
    {
        return (Vec::new(), None, None);
    }
    let forge_video = &forge_item.waybill_output.waybill_encoding_video;
    let forge_pixel = forge_pixel::forge_pixel_read(forge_item, forge_evidence);
    let mut forge_adjustments = forge_geometry_read(forge_item, forge_evidence);
    let forge_color_chain =
        forge_color_append(&mut forge_adjustments, &forge_evidence.forge_video_effects);
    if let Some((forge_width, forge_height)) = forge_evidence.forge_video_scale {
        forge_adjustments.push(JobProcessAdjustment::JobScaleAdjustment {
            job_scale_width: forge_width,
            job_scale_height: forge_height,
            job_scale_reaction: forge_video.waybill_reactive_sizing,
            job_scale_range: forge_color_chain.then(|| forge_range_check(forge_item)),
        });
        forge_adjustments.push(JobProcessAdjustment::JobRatioAdjustment);
    }

    if forge_color_chain {
        if forge_evidence.forge_video_scale.is_none() {
            forge_adjustments.push(JobProcessAdjustment::JobRangeAdjustment(forge_range_check(
                forge_item,
            )));
        }
        forge_adjustments.push(JobProcessAdjustment::JobFormatAdjustment(
            forge_format_read(forge_item, &forge_pixel),
        ));
    }

    let forge_fps = forge_video.waybill_video_fps.trim();
    let forge_rate = (!forge_evidence.forge_fps_source && forge_fps_check(forge_fps))
        .then(|| String::from(forge_fps));
    let forge_pixel = (!forge_pixel.is_empty()).then_some(forge_pixel);
    (forge_adjustments, forge_rate, forge_pixel)
}

pub(super) fn forge_preview_build(
    forge_crop: &FramerIntent,
    forge_effects: &ColoristEffects,
) -> Vec<JobProcessAdjustment> {
    let mut forge_adjustments = Vec::new();
    forge_orientation_append(
        &mut forge_adjustments,
        forge_crop.framer_intent_flip.framer_horizontal_flip,
        forge_crop.framer_intent_flip.framer_vertical_flip,
        forge_crop.framer_intent_rotation,
    );
    let _ = forge_color_append(&mut forge_adjustments, forge_effects);
    forge_adjustments
}

fn forge_orientation_append(
    forge_adjustments: &mut Vec<JobProcessAdjustment>,
    forge_horizontal_flip: bool,
    forge_vertical_flip: bool,
    forge_rotation: FramerRotation,
) {
    if forge_horizontal_flip {
        forge_adjustments.push(JobProcessAdjustment::JobMirrorAdjustment);
    }
    if forge_vertical_flip {
        forge_adjustments.push(JobProcessAdjustment::JobInversionAdjustment);
    }
    match forge_rotation {
        FramerRotation::FramerClockwiseRotation => {
            forge_adjustments.push(JobProcessAdjustment::JobTurnAdjustment(
                JobProcessTurn::JobClockwiseTurn,
            ));
        }
        FramerRotation::FramerRotationHalf => {
            forge_adjustments.push(JobProcessAdjustment::JobTurnAdjustment(
                JobProcessTurn::JobClockwiseTurn,
            ));
            forge_adjustments.push(JobProcessAdjustment::JobTurnAdjustment(
                JobProcessTurn::JobClockwiseTurn,
            ));
        }
        FramerRotation::FramerCounterclockwiseRotation => {
            forge_adjustments.push(JobProcessAdjustment::JobTurnAdjustment(
                JobProcessTurn::JobCounterclockwiseTurn,
            ));
        }
        _ => {}
    }
}

fn forge_geometry_read(
    forge_item: &WaybillItem,
    forge_evidence: &ForgeVideoEvidence,
) -> Vec<JobProcessAdjustment> {
    let forge_crop = &forge_item.waybill_crop;
    let mut forge_adjustments = Vec::new();
    forge_orientation_append(
        &mut forge_adjustments,
        forge_crop.framer_intent_flip.framer_horizontal_flip,
        forge_crop.framer_intent_flip.framer_vertical_flip,
        forge_crop.framer_intent_rotation,
    );
    let forge_edges = forge_evidence.forge_video_edges;
    if forge_edges.framer_left_edge != 0
        || forge_edges.framer_top_edge != 0
        || forge_edges.framer_right_edge != 0
        || forge_edges.framer_bottom_edge != 0
    {
        forge_adjustments.push(JobProcessAdjustment::JobCropAdjustment(forge_edges));
    }
    forge_adjustments
}

fn forge_color_append(
    forge_adjustments: &mut Vec<JobProcessAdjustment>,
    forge_effects: &ColoristEffects,
) -> bool {
    let mut forge_tones = Vec::new();
    let mut forge_tone_rank: Option<u8> = None;
    let mut forge_color_chain = false;
    for forge_effect in &forge_effects.colorist_effects_entries {
        match &forge_effect.colorist_effect_stage {
            ColoristStage::ColoristStageContrast {
                colorist_stage_value,
            } => forge_tone_update(
                forge_adjustments,
                &mut forge_tones,
                &mut forge_tone_rank,
                0,
                JobProcessTone::JobToneContrast(*colorist_stage_value),
            ),
            ColoristStage::ColoristStageBrightness {
                colorist_stage_value,
            } => forge_tone_update(
                forge_adjustments,
                &mut forge_tones,
                &mut forge_tone_rank,
                1,
                JobProcessTone::JobToneBrightness(*colorist_stage_value),
            ),
            ColoristStage::ColoristStageGamma {
                colorist_stage_gamma,
                colorist_stage_red,
                colorist_stage_green,
                colorist_stage_blue,
                colorist_stage_highlight,
            } => {
                forge_tone_update(
                    forge_adjustments,
                    &mut forge_tones,
                    &mut forge_tone_rank,
                    2,
                    JobProcessTone::JobToneGamma(*colorist_stage_gamma),
                );
                for (forge_value, forge_tone) in [
                    (
                        *colorist_stage_red,
                        JobProcessTone::JobToneRed(*colorist_stage_red),
                    ),
                    (
                        *colorist_stage_green,
                        JobProcessTone::JobToneGreen(*colorist_stage_green),
                    ),
                    (
                        *colorist_stage_blue,
                        JobProcessTone::JobToneBlue(*colorist_stage_blue),
                    ),
                    (
                        *colorist_stage_highlight,
                        JobProcessTone::JobToneWeight(*colorist_stage_highlight),
                    ),
                ] {
                    if forge_value != 1.0 {
                        forge_tones.push(forge_tone);
                    }
                }
            }
            ColoristStage::ColoristStageSaturation {
                colorist_stage_value,
            } => forge_tone_update(
                forge_adjustments,
                &mut forge_tones,
                &mut forge_tone_rank,
                3,
                JobProcessTone::JobToneSaturation(*colorist_stage_value),
            ),
            ColoristStage::ColoristStageBalance {
                colorist_stage_method,
                colorist_stage_saturation,
            } => forge_chain_append(
                forge_adjustments,
                &mut forge_tones,
                &mut forge_tone_rank,
                &mut forge_color_chain,
                JobProcessAdjustment::JobBalanceAdjustment {
                    job_balance_method: *colorist_stage_method,
                    job_balance_saturation: *colorist_stage_saturation,
                },
            ),
            ColoristStage::ColoristStageManual {
                colorist_stage_saturation,
                colorist_stage_red,
                colorist_stage_green,
                colorist_stage_blue,
            } => {
                forge_chain_append(
                    forge_adjustments,
                    &mut forge_tones,
                    &mut forge_tone_rank,
                    &mut forge_color_chain,
                    JobProcessAdjustment::JobMixerAdjustment {
                        job_mixer_red: *colorist_stage_red,
                        job_mixer_green: *colorist_stage_green,
                        job_mixer_blue: *colorist_stage_blue,
                    },
                );
                if *colorist_stage_saturation != 1.0 {
                    forge_adjustments.push(JobProcessAdjustment::JobToneAdjustment(alloc::vec![
                        JobProcessTone::JobToneSaturation(*colorist_stage_saturation)
                    ]));
                }
            }
            ColoristStage::ColoristStageExposure {
                colorist_stage_value,
            } => forge_chain_append(
                forge_adjustments,
                &mut forge_tones,
                &mut forge_tone_rank,
                &mut forge_color_chain,
                JobProcessAdjustment::JobExposureAdjustment(*colorist_stage_value),
            ),
            ColoristStage::ColoristStageCurve {
                colorist_stage_master,
                colorist_stage_red,
                colorist_stage_green,
                colorist_stage_blue,
            } => {
                forge_tone_append(forge_adjustments, &mut forge_tones, &mut forge_tone_rank);
                let forge_curves = [
                    colorist_stage_master,
                    colorist_stage_red,
                    colorist_stage_green,
                    colorist_stage_blue,
                ]
                .map(|forge_points| {
                    (*forge_points != COLORIST_BASELINE_POINTS).then(|| forge_points.to_vec())
                });
                if forge_curves.iter().any(Option::is_some) {
                    let [forge_master, forge_red, forge_green, forge_blue] = forge_curves;
                    forge_adjustments.push(JobProcessAdjustment::JobCurveAdjustment {
                        job_curve_master: forge_master,
                        job_curve_red: forge_red,
                        job_curve_green: forge_green,
                        job_curve_blue: forge_blue,
                    });
                    forge_color_chain = true;
                }
            }
        }
    }

    forge_tone_append(forge_adjustments, &mut forge_tones, &mut forge_tone_rank);
    forge_color_chain
}

fn forge_tone_update(
    forge_adjustments: &mut Vec<JobProcessAdjustment>,
    forge_tones: &mut Vec<JobProcessTone>,
    forge_tone_rank: &mut Option<u8>,
    forge_stage_rank: u8,
    forge_tone: JobProcessTone,
) {
    if forge_tone_rank.is_some_and(|forge_rank| forge_stage_rank <= forge_rank) {
        forge_tone_append(forge_adjustments, forge_tones, forge_tone_rank);
    }
    *forge_tone_rank = Some(forge_stage_rank);
    forge_tones.push(forge_tone);
}

fn forge_tone_append(
    forge_adjustments: &mut Vec<JobProcessAdjustment>,
    forge_tones: &mut Vec<JobProcessTone>,
    forge_tone_rank: &mut Option<u8>,
) {
    if !forge_tones.is_empty() {
        forge_adjustments.push(JobProcessAdjustment::JobToneAdjustment(core::mem::take(
            forge_tones,
        )));
    }
    *forge_tone_rank = None;
}

fn forge_chain_append(
    forge_adjustments: &mut Vec<JobProcessAdjustment>,
    forge_tones: &mut Vec<JobProcessTone>,
    forge_tone_rank: &mut Option<u8>,
    forge_color_chain: &mut bool,
    forge_adjustment: JobProcessAdjustment,
) {
    forge_tone_append(forge_adjustments, forge_tones, forge_tone_rank);
    forge_adjustments.push(forge_adjustment);
    *forge_color_chain = true;
}

fn forge_range_check(forge_item: &WaybillItem) -> bool {
    let forge_media = forge_item.waybill_source_media.as_ref();
    let forge_source_pixel = forge_media
        .and_then(|forge_media| forge_media.notary_summary_pixel.as_deref())
        .unwrap_or("");
    let forge_source_range = forge_media
        .and_then(|forge_media| forge_media.notary_summary_range.as_deref())
        .unwrap_or("");
    forge_source_range.eq_ignore_ascii_case("pc")
        || forge_source_pixel
            .get(..4)
            .is_some_and(|forge_token| forge_token.eq_ignore_ascii_case("yuvj"))
}

fn forge_format_read(forge_item: &WaybillItem, forge_pixel: &str) -> String {
    forge_pixel::forge_pixel_select(
        (!forge_pixel.is_empty()).then_some(forge_pixel),
        forge_item
            .waybill_source_media
            .as_ref()
            .and_then(|forge_media| forge_media.notary_summary_pixel.as_deref()),
    )
}

fn forge_fps_check(forge_fps: &str) -> bool {
    if forge_fps.is_empty() {
        return false;
    }
    if let Ok(forge_rate) = forge_fps.parse::<f64>() {
        return forge_rate.is_finite() && forge_rate > 0.0;
    }
    let mut forge_parts = forge_fps.split('/');
    let (Some(forge_numerator), Some(forge_denominator), None) =
        (forge_parts.next(), forge_parts.next(), forge_parts.next())
    else {
        return false;
    };
    matches!(
        (
            forge_numerator.trim().parse::<i64>(),
            forge_denominator.trim().parse::<i64>()
        ),
        (Ok(forge_numerator), Ok(forge_denominator))
            if forge_numerator > 0 && forge_denominator > 0
    )
}
