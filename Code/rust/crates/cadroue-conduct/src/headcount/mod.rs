pub mod contract;
mod convert;

use alloc::vec::Vec;

use cadroue_workbench::atelier::{AtelierEntrance, contract::AtelierContract as _};
use cadroue_workbench::headcount::HeadcountEntrance as WorkbenchEntrance;
use cadroue_workbench::headcount::contract::{
    HeadcountContract as _, HeadcountDetail, HeadcountEncoding, HeadcountExit, HeadcountMeter,
    HeadcountOffer, HeadcountSide,
};
use cadroue_workbench::quire::{
    QuireEntrance,
    contract::{QuireContract as _, QuireKind},
};
use cadroue_workbench::roster::RosterEntrance;
use cadroue_workbench::roster::contract::RosterContract as _;

use crate::conduct::contract::ConductSession;
use crate::conduct::{
    ConductStringItem, conduct_array_read, conduct_number_split, conduct_option_read,
    conduct_slice_read, conduct_string_build,
};
use crate::headcount::contract::*;

#[unsafe(no_mangle)]
pub unsafe extern "system" fn headcount_list_read(
    conduct_session: *const ConductSession,
    headcount_tab: *const [u8; 16],
    conduct_context: isize,
    headcount_sink: HeadcountViewSink,
) -> u8 {
    let headcount_atelier = &unsafe { &*conduct_session }.conduct_atelier;
    let (headcount_sharing, headcount_view) = match WorkbenchEntrance.headcount_view_read(
        &headcount_atelier.headcount_rack,
        &headcount_atelier.atelier_foreman,
        unsafe { *headcount_tab },
    ) {
        Ok(headcount_view) => headcount_view,
        Err(headcount_refusal) => return headcount_refusal as u8,
    };
    let mut headcount_lines = Vec::new();
    let mut headcount_groups = Vec::with_capacity(headcount_view.headcount_sheets.len());
    let mut headcount_sheets = Vec::with_capacity(headcount_view.headcount_sheets.len());
    for headcount_sheet in &headcount_view.headcount_sheets {
        let mut headcount_group_list = Vec::with_capacity(headcount_sheet.headcount_folios.len());
        for headcount_folio in &headcount_sheet.headcount_folios {
            let headcount_line_list: Vec<_> = headcount_folio
                .headcount_lines
                .iter()
                .map(|headcount_line| {
                    let (headcount_low_word, headcount_high_word) =
                        conduct_number_split(headcount_line.headcount_length);
                    HeadcountLineItem {
                        headcount_identity: headcount_line.headcount_identity,
                        headcount_kind: headcount_line.headcount_kind as u8,
                        headcount_tab_byte: headcount_line.headcount_tab.as_ptr(),
                        headcount_tab_length: headcount_line.headcount_tab.len(),
                        headcount_name: headcount_string_read(
                            headcount_line.headcount_name.as_deref(),
                        ),
                        headcount_line_measurement: u8::from(
                            headcount_line.headcount_line_measurement,
                        ),
                        headcount_urgency: u8::from(headcount_line.headcount_urgency),
                        headcount_low_word,
                        headcount_high_word,
                        headcount_fraction: headcount_line.headcount_fraction,
                        headcount_condition: headcount_line.headcount_condition as u8,
                        headcount_keeper: headcount_line.headcount_keeper as u8,
                        headcount_ratio: conduct_option_read(headcount_line.headcount_ratio),
                        headcount_stage: u8::from(headcount_line.headcount_stage),
                        headcount_subject: u8::from(headcount_line.headcount_subject),
                        headcount_selection: u8::from(headcount_line.headcount_selection),
                    }
                })
                .collect();
            headcount_group_list.push(HeadcountGroupItem {
                headcount_name: headcount_string_read(headcount_folio.headcount_name.as_deref()),
                headcount_line_pointer: headcount_line_list.as_ptr(),
                headcount_line_count: headcount_line_list.len(),
            });
            headcount_lines.push(headcount_line_list);
        }
        headcount_sheets.push(HeadcountSheetItem {
            headcount_batch: headcount_sheet.headcount_batch,
            headcount_opening: conduct_option_read(headcount_sheet.headcount_opening),
            headcount_input_number: headcount_sheet.headcount_input_number,
            headcount_completion: u8::from(headcount_sheet.headcount_completion),
            headcount_selection: u8::from(headcount_sheet.headcount_selection),
            headcount_group_pointer: headcount_group_list.as_ptr(),
            headcount_group_count: headcount_group_list.len(),
        });
        headcount_groups.push(headcount_group_list);
    }
    let headcount_item = contract::HeadcountViewItem {
        headcount_sharing: headcount_sharing.into(),
        headcount_sheet_pointer: headcount_sheets.as_ptr(),
        headcount_sheet_count: headcount_sheets.len(),
    };
    unsafe { headcount_sink(conduct_context, &headcount_item) };
    1
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn headcount_relay_apply(
    conduct_session: *mut ConductSession,
    headcount_tab: *const [u8; 16],
    headcount_identity: *const [u8; 16],
    headcount_target: *const [u8; 16],
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let headcount_atelier = &mut conduct_session.conduct_atelier;
    let headcount_target = unsafe { *headcount_target };
    if headcount_target == unsafe { *headcount_tab } {
        return 3;
    }
    if matches!(
        QuireEntrance.quire_kind_read(&headcount_atelier.atelier_quire, headcount_target),
        None | Some(QuireKind::QuireKindBatch)
    ) {
        return 2;
    }
    let Some(headcount_board) = headcount_atelier
        .headcount_rack
        .get(unsafe { &*headcount_tab })
    else {
        return 2;
    };
    let headcount_paths =
        WorkbenchEntrance.headcount_relay_read(headcount_board, unsafe { *headcount_identity });
    if headcount_paths.is_empty() {
        return 2;
    }
    match AtelierEntrance.lading_add(
        headcount_atelier,
        headcount_target,
        &headcount_paths,
        conduct_session.conduct_gate.as_deref(),
    ) {
        Ok(Some(_)) => 1,
        Ok(None) => 2,
        Err(_) => 3,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn headcount_offer_read(
    conduct_session: *const ConductSession,
    headcount_tab: *const [u8; 16],
    headcount_identity: *const [u8; 16],
    headcount_output: *mut usize,
) -> u8 {
    let headcount_atelier = &unsafe { &*conduct_session }.conduct_atelier;
    let headcount_offer = headcount_atelier
        .headcount_rack
        .get(unsafe { &*headcount_tab })
        .map_or(HeadcountOffer::HeadcountOfferAbsence, |headcount_board| {
            WorkbenchEntrance.headcount_offer_read(headcount_board, unsafe { *headcount_identity })
        });
    let (headcount_kind, headcount_count) = match headcount_offer {
        HeadcountOffer::HeadcountOfferAbsence => (0, 0),
        HeadcountOffer::HeadcountOfferRenewal(headcount_count) => (1, headcount_count),
        HeadcountOffer::HeadcountOfferCancellation(headcount_count) => (2, headcount_count),
        HeadcountOffer::HeadcountOfferRelay(headcount_count) => (3, headcount_count),
    };
    unsafe { *headcount_output = headcount_count };
    headcount_kind
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn headcount_batch_select(
    conduct_session: *mut ConductSession,
    headcount_tab: *const [u8; 16],
    headcount_batch: *const [u8; 16],
) -> u8 {
    let headcount_atelier = &mut unsafe { &mut *conduct_session }.conduct_atelier;
    let headcount_presence = RosterEntrance.roster_batch_select(
        &headcount_atelier.atelier_foreman,
        &mut headcount_atelier.headcount_rack,
        unsafe { *headcount_tab },
        unsafe { *headcount_batch },
    );
    if headcount_presence { 1 } else { 2 }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn headcount_entrance_select(
    conduct_session: *mut ConductSession,
    headcount_tab: *const [u8; 16],
    headcount_identity: *const [u8; 16],
    headcount_range: u8,
    headcount_inversion: u8,
    headcount_order: *const [u8; 16],
    headcount_count: usize,
) -> u8 {
    let headcount_atelier = &mut unsafe { &mut *conduct_session }.conduct_atelier;
    let headcount_order = unsafe { conduct_slice_read(headcount_order, headcount_count) };
    let headcount_presence = RosterEntrance.roster_line_select(
        &headcount_atelier.atelier_foreman,
        &mut headcount_atelier.headcount_rack,
        unsafe { *headcount_tab },
        unsafe { *headcount_identity },
        headcount_range != 0,
        headcount_inversion != 0,
        headcount_order,
    );
    if headcount_presence { 1 } else { 2 }
}
#[unsafe(no_mangle)]
pub unsafe extern "system" fn headcount_entrance_load(
    conduct_session: *mut ConductSession,
    headcount_tab: *const [u8; 16],
) -> u8 {
    let headcount_atelier = &mut unsafe { &mut *conduct_session }.conduct_atelier;
    AtelierEntrance
        .atelier_board_load(headcount_atelier, unsafe { *headcount_tab })
        .map_or_else(|headcount_refusal| headcount_refusal as u8, |()| 1)
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn headcount_detail_read(
    conduct_session: *const ConductSession,
    headcount_tab: *const [u8; 16],
    conduct_context: isize,
    headcount_job_sink: contract::HeadcountJobSink,
    headcount_batch_sink: contract::HeadcountBatchSink,
) -> u8 {
    let headcount_atelier = &unsafe { &*conduct_session }.conduct_atelier;
    let headcount_detail = match WorkbenchEntrance
        .headcount_detail_read(&headcount_atelier.headcount_rack, unsafe { *headcount_tab })
    {
        Ok(headcount_detail) => headcount_detail,
        Err(headcount_refusal) => return headcount_refusal as u8,
    };
    match headcount_detail {
        HeadcountDetail::HeadcountDetailLine(headcount_job) => {
            let headcount_video = headcount_extra_read(&headcount_job.headcount_video);
            let headcount_audio = headcount_extra_read(&headcount_job.headcount_audio);
            let headcount_source = conduct_array_read(&headcount_job.headcount_sources);
            let headcount_item = HeadcountJobItem {
                headcount_source: headcount_side_build(&headcount_job.headcount_source),
                headcount_output: headcount_side_build(&headcount_job.headcount_output),
                headcount_sound: u8::from(headcount_job.headcount_sound),
                headcount_meter: headcount_meter_build(&headcount_job.headcount_meter),
                headcount_condition: headcount_job.headcount_condition as u8,
                headcount_phase: headcount_job.headcount_phase as u8,
                headcount_keeper: headcount_job.headcount_keeper as u8,
                headcount_message: conduct_string_build(&headcount_job.headcount_message),
                headcount_exit: headcount_exit_build(headcount_job.headcount_exit.as_ref()),
                headcount_tab: conduct_string_build(&headcount_job.headcount_tab),
                headcount_source_pointer: headcount_source.as_ptr(),
                headcount_source_count: headcount_source.len(),
                headcount_destination: conduct_string_build(&headcount_job.headcount_destination),
                headcount_creation: headcount_job.headcount_creation,
                headcount_onset: conduct_option_read(headcount_job.headcount_onset),
                headcount_terminus: conduct_option_read(headcount_job.headcount_terminus),
                headcount_attempt_number: headcount_job.headcount_attempt_number,
                headcount_urgency: u8::from(headcount_job.headcount_urgency),
                headcount_video: headcount_encoding_build(
                    &headcount_job.headcount_video,
                    &headcount_video,
                ),
                headcount_audio: headcount_encoding_build(
                    &headcount_job.headcount_audio,
                    &headcount_audio,
                ),
            };
            unsafe { headcount_job_sink(conduct_context, &headcount_item) };
        }
        HeadcountDetail::HeadcountDetailBatch(headcount_batch) => {
            let headcount_output = conduct_array_read(&headcount_batch.headcount_outputs);
            let headcount_source = conduct_array_read(&headcount_batch.headcount_sources);
            let headcount_item = HeadcountBatchItem {
                headcount_meter: headcount_meter_build(&headcount_batch.headcount_meter),
                headcount_source_total: conduct_option_read(headcount_batch.headcount_source_total),
                headcount_output_total: conduct_option_read(headcount_batch.headcount_output_total),
                headcount_source_pointer: headcount_source.as_ptr(),
                headcount_source_count: headcount_source.len(),
                headcount_output_pointer: headcount_output.as_ptr(),
                headcount_output_count: headcount_output.len(),
            };
            unsafe { headcount_batch_sink(conduct_context, &headcount_item) };
        }
    }
    1
}
fn headcount_side_build(headcount_side: &HeadcountSide) -> HeadcountSideItem {
    let (headcount_size_state, headcount_size) =
        convert::headcount_fact_convert(&headcount_side.headcount_size);
    let (headcount_scale_state, headcount_width, headcount_height, headcount_scale) =
        convert::headcount_scale_read(&headcount_side.headcount_scale);
    let (headcount_rate_state, headcount_frequency, headcount_rate) =
        convert::headcount_rate_read(&headcount_side.headcount_rate);
    let (headcount_interval_state, headcount_keyframe) =
        convert::headcount_fact_convert(&headcount_side.headcount_keyframe);
    let (headcount_duration_state, headcount_duration) =
        convert::headcount_fact_convert(&headcount_side.headcount_duration);
    let (headcount_loudness_state, headcount_loudness) =
        convert::headcount_fact_convert(&headcount_side.headcount_loudness);
    HeadcountSideItem {
        headcount_size_state,
        headcount_size,
        headcount_width,
        headcount_height,
        headcount_scale_state,
        headcount_scale: conduct_string_build(headcount_scale),
        headcount_frequency,
        headcount_rate_state,
        headcount_rate: conduct_string_build(headcount_rate),
        headcount_interval_state,
        headcount_keyframe,
        headcount_duration_state,
        headcount_duration,
        headcount_loudness_state,
        headcount_loudness,
        headcount_coding: headcount_string_read(headcount_side.headcount_coding.as_deref()),
        headcount_bitrate: conduct_option_read(headcount_side.headcount_bitrate),
        headcount_samplerate: conduct_option_read(headcount_side.headcount_samplerate),
        headcount_extension: headcount_string_read(headcount_side.headcount_extension.as_deref()),
    }
}

fn headcount_meter_build(headcount_meter: &HeadcountMeter) -> HeadcountMeterItem {
    HeadcountMeterItem {
        headcount_span: conduct_option_read(headcount_meter.headcount_span),
        headcount_speed: conduct_option_read(headcount_meter.headcount_speed),
        headcount_ratio: conduct_option_read(headcount_meter.headcount_ratio),
    }
}

fn headcount_encoding_build(
    headcount_encoding: &HeadcountEncoding,
    headcount_pair: &[HeadcountExtraItem],
) -> HeadcountEncodingItem {
    HeadcountEncodingItem {
        headcount_mode: conduct_string_build(&headcount_encoding.headcount_mode),
        headcount_stream: conduct_string_build(&headcount_encoding.headcount_stream),
        headcount_conversion: u8::from(headcount_encoding.headcount_conversion),
        headcount_encoder: conduct_string_build(&headcount_encoding.headcount_encoder),
        headcount_control: conduct_string_build(&headcount_encoding.headcount_control),
        headcount_quality: conduct_string_build(&headcount_encoding.headcount_quality),
        headcount_speed: headcount_string_read(headcount_encoding.headcount_speed.as_deref()),
        headcount_pixel: conduct_string_build(&headcount_encoding.headcount_pixel),
        headcount_extra_pointer: headcount_pair.as_ptr(),
        headcount_extra_count: headcount_pair.len(),
        headcount_samplerate: conduct_string_build(&headcount_encoding.headcount_samplerate),
        headcount_channels: conduct_string_build(&headcount_encoding.headcount_channels),
    }
}

fn headcount_extra_read(headcount_encoding: &HeadcountEncoding) -> Vec<HeadcountExtraItem> {
    headcount_encoding
        .headcount_extras
        .iter()
        .map(|(headcount_key, headcount_value)| HeadcountExtraItem {
            headcount_key: conduct_string_build(headcount_key),
            headcount_value: conduct_string_build(headcount_value),
        })
        .collect()
}

fn headcount_string_read(
    headcount_string: Option<&str>,
) -> crate::conduct::ConductOptionItem<ConductStringItem> {
    conduct_option_read(headcount_string.map(conduct_string_build))
}

fn headcount_exit_build(headcount_exit: Option<&HeadcountExit>) -> HeadcountExitItem {
    let headcount_symbol =
        headcount_exit.and_then(|headcount_item| headcount_item.headcount_exit_symbol.as_deref());
    HeadcountExitItem {
        headcount_exit_presence: u8::from(headcount_exit.is_some()),
        headcount_exit_code: headcount_exit
            .map_or(0, |headcount_item| headcount_item.headcount_exit_code),
        headcount_exit_key: headcount_exit
            .map_or_else(ConductStringItem::default, |headcount_item| {
                conduct_string_build(&headcount_item.headcount_exit_key)
            }),
        headcount_symbol_presence: u8::from(headcount_symbol.is_some()),
        headcount_exit_symbol: headcount_symbol
            .map_or_else(ConductStringItem::default, conduct_string_build),
        headcount_exit_visibility: u8::from(
            headcount_exit.is_some_and(|headcount_item| headcount_item.headcount_exit_visibility),
        ),
    }
}
