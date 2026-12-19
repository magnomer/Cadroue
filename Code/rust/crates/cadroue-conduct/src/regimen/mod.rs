mod color;
pub mod contract;
mod convert;
mod parse;

use alloc::string::String;

use cadroue_workbench::quire::QuireEntrance as QuireWork;
use cadroue_workbench::quire::contract::{QuireContract as _, QuireKind};
use cadroue_workbench::regimen::{
    RegimenEntrance as WorkbenchEntrance,
    contract::{
        RegimenContract as _, RegimenRefusal, RegimenSession, RegimenStanding, RegimenVerdict,
    },
};

use crate::conduct::contract::{ConductSession, ConductStringSink};
use crate::conduct::{conduct_paths_read, conduct_string_send, conduct_wide_read};
use crate::regimen::contract::{
    RegimenHistogramSink, RegimenHistogramSnapshot, RegimenInput, RegimenViewSink,
};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn regimen_gate_run(
    conduct_session: *mut ConductSession,
    regimen_input: *const RegimenInput,
    regimen_marker: *mut [u8; 16],
    regimen_marker_presence: *mut u8,
    conduct_context: isize,
    conduct_sink: ConductStringSink,
) -> u8 {
    let regimen_result = unsafe { regimen_input_run(&mut *conduct_session, &*regimen_input) };
    let (regimen_code, regimen_point, regimen_detail) =
        convert::regimen_reply_format(regimen_result);
    unsafe {
        *regimen_marker = regimen_point.unwrap_or([0; 16]);
        *regimen_marker_presence = u8::from(regimen_point.is_some());
    }
    if let Some(regimen_detail) = regimen_detail {
        unsafe { conduct_string_send(conduct_context, conduct_sink, &regimen_detail) };
    }
    regimen_code
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn regimen_read(
    conduct_session: *const ConductSession,
    regimen_tab: *const [u8; 16],
    conduct_context: isize,
    regimen_sink: RegimenViewSink,
) {
    let regimen_snapshot = WorkbenchEntrance
        .regimen_snapshot_read(regimen_state_read(unsafe { &*conduct_session }), unsafe {
            *regimen_tab
        });
    match regimen_snapshot.as_ref() {
        Some(regimen_snapshot) => {
            let regimen_buffers = convert::regimen_buffers_build(regimen_snapshot);
            let regimen_view = convert::regimen_view_build(regimen_snapshot, &regimen_buffers);
            unsafe { regimen_sink(conduct_context, &regimen_view) };
        }
        None => {
            let regimen_view = convert::regimen_empty_build();
            unsafe { regimen_sink(conduct_context, &regimen_view) };
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn regimen_sample_read(
    conduct_session: *const ConductSession,
    regimen_source: *const u16,
    regimen_source_length: usize,
    regimen_cursor: f64,
    regimen_abscissa: f64,
    regimen_ordinate: f64,
    regimen_method: u32,
    regimen_color: *mut [u8; 3],
) -> u8 {
    let Some((regimen_balance_method, regimen_region)) = color::regimen_sample_check(
        regimen_cursor,
        regimen_abscissa,
        regimen_ordinate,
        regimen_method,
    ) else {
        unsafe { *regimen_color = [0; 3] };
        return 2;
    };
    let regimen_source = unsafe { conduct_wide_read(regimen_source, regimen_source_length) };
    match WorkbenchEntrance.regimen_sample_read(
        regimen_state_read(unsafe { &*conduct_session }),
        &regimen_source,
        regimen_cursor,
        regimen_region,
        regimen_balance_method,
        &|| false,
    ) {
        Some(regimen_value) => {
            unsafe { *regimen_color = regimen_value };
            1
        }
        None => {
            unsafe { *regimen_color = [0; 3] };
            3
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn regimen_histogram_read(
    conduct_session: *const ConductSession,
    regimen_source: *const u16,
    regimen_source_length: usize,
    regimen_cursor: f64,
    conduct_context: isize,
    regimen_sink: RegimenHistogramSink,
) -> u8 {
    if !color::regimen_cursor_check(regimen_cursor) {
        return 2;
    }
    let regimen_source = unsafe { conduct_wide_read(regimen_source, regimen_source_length) };
    let Some(regimen_histogram) = WorkbenchEntrance.regimen_histogram_read(
        regimen_state_read(unsafe { &*conduct_session }),
        &regimen_source,
        regimen_cursor,
        &|| false,
    ) else {
        return 3;
    };
    let regimen_snapshot = RegimenHistogramSnapshot {
        regimen_histogram_master: regimen_histogram.regimen_histogram_master.as_ptr(),
        regimen_histogram_red: regimen_histogram.regimen_histogram_red.as_ptr(),
        regimen_histogram_green: regimen_histogram.regimen_histogram_green.as_ptr(),
        regimen_histogram_blue: regimen_histogram.regimen_histogram_blue.as_ptr(),
    };
    unsafe { regimen_sink(conduct_context, &regimen_snapshot) };
    1
}

unsafe fn regimen_input_run(
    conduct_session: &mut ConductSession,
    regimen_input: &RegimenInput,
) -> Result<RegimenVerdict, String> {
    let regimen_tab = unsafe { *regimen_input.regimen_tab };
    let regimen_flag = regimen_input.regimen_flag != 0;
    let regimen_file_paths = unsafe {
        conduct_paths_read(
            regimen_input.regimen_path_units,
            regimen_input.regimen_path_lengths,
            regimen_input.regimen_path_count,
        )
    };
    let Some(regimen_session) = regimen_tab_seek(conduct_session, regimen_tab) else {
        return Ok(RegimenVerdict {
            regimen_standing_kind: RegimenStanding::RegimenStandingParity,
            regimen_refusal_kind: Some(RegimenRefusal::RegimenRefusalAccess),
            regimen_point_marker: None,
        });
    };
    (|| -> Option<Result<RegimenVerdict, String>> {
        let regimen_result = match regimen_input.regimen_kind {
            0 => WorkbenchEntrance.regimen_section_enable(
                regimen_session,
                &regimen_file_paths,
                regimen_tab,
                parse::regimen_section_parse(regimen_input.regimen_code)?,
                regimen_flag,
            ),
            1 => WorkbenchEntrance.regimen_section_persist(
                regimen_session,
                &regimen_file_paths,
                regimen_tab,
                parse::regimen_section_parse(regimen_input.regimen_code)?,
                regimen_flag,
            ),
            3 => {
                let regimen_payload = unsafe {
                    conduct_wide_read(
                        regimen_input.regimen_first_payload,
                        regimen_input.regimen_first_length,
                    )
                };
                let (regimen_slot, regimen_value) =
                    parse::regimen_inset_read(regimen_input.regimen_code, &regimen_payload)?;
                WorkbenchEntrance.regimen_inset_set(
                    regimen_session,
                    &regimen_file_paths,
                    regimen_tab,
                    regimen_slot,
                    regimen_value,
                )
            }
            4 => {
                let regimen_width = unsafe {
                    conduct_wide_read(
                        regimen_input.regimen_first_payload,
                        regimen_input.regimen_first_length,
                    )
                };
                let regimen_height = unsafe {
                    conduct_wide_read(
                        regimen_input.regimen_second_payload,
                        regimen_input.regimen_second_length,
                    )
                };
                let (regimen_width, regimen_height) =
                    parse::regimen_ratio_read(&regimen_width, &regimen_height)?;
                WorkbenchEntrance.regimen_ratio_set(
                    regimen_session,
                    &regimen_file_paths,
                    regimen_tab,
                    regimen_width,
                    regimen_height,
                )
            }
            5 => WorkbenchEntrance.regimen_option_select(
                regimen_session,
                &regimen_file_paths,
                regimen_tab,
                parse::regimen_option_parse(
                    regimen_input.regimen_code,
                    regimen_input.regimen_first_number,
                )?,
            ),
            6 => WorkbenchEntrance.regimen_flag_change(
                regimen_session,
                &regimen_file_paths,
                regimen_tab,
                parse::regimen_flag_parse(regimen_input.regimen_code)?,
                regimen_flag,
            ),
            7 => WorkbenchEntrance.regimen_crop_draw(
                regimen_session,
                &regimen_file_paths,
                regimen_tab,
                parse::regimen_crop_build(regimen_input.regimen_crop_values)?,
            ),
            8 => WorkbenchEntrance.regimen_balance_apply(
                regimen_session,
                regimen_tab,
                color::regimen_balance_parse(
                    regimen_input.regimen_code,
                    regimen_input.regimen_first_number,
                    regimen_input.regimen_first_value,
                )?,
                &regimen_file_paths,
            ),
            9 => WorkbenchEntrance.regimen_color_apply(
                regimen_session,
                regimen_tab,
                color::regimen_color_parse(
                    regimen_input.regimen_code,
                    regimen_input.regimen_first_value,
                )?,
                &regimen_file_paths,
            ),
            10 => {
                let regimen_point = regimen_flag.then(|| unsafe { *regimen_input.regimen_point });
                WorkbenchEntrance.regimen_color_apply(
                    regimen_session,
                    regimen_tab,
                    color::regimen_curve_parse(
                        regimen_input.regimen_code,
                        regimen_input.regimen_first_number,
                        regimen_point,
                        regimen_input.regimen_first_value,
                        regimen_input.regimen_second_value,
                    )?,
                    &regimen_file_paths,
                )
            }
            _ => return None,
        };
        Some(regimen_result)
    })()
    .unwrap_or_else(color::regimen_refusal_build)
}

fn regimen_state_read(conduct_session: &ConductSession) -> &RegimenSession {
    &conduct_session.conduct_atelier.atelier_rack.atelier_regimen
}

fn regimen_state_seek(conduct_session: &mut ConductSession) -> &mut RegimenSession {
    &mut conduct_session.conduct_atelier.atelier_rack.atelier_regimen
}

fn regimen_tab_seek(
    conduct_session: &mut ConductSession,
    regimen_tab: [u8; 16],
) -> Option<&mut RegimenSession> {
    let regimen_kind =
        QuireWork.quire_kind_read(&conduct_session.conduct_atelier.atelier_quire, regimen_tab);
    (regimen_kind == Some(QuireKind::QuireKindEdit)
        && WorkbenchEntrance
            .regimen_snapshot_read(regimen_state_read(conduct_session), regimen_tab)
            .is_some())
    .then(|| regimen_state_seek(conduct_session))
}
