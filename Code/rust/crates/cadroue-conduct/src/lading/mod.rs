pub mod contract;
mod parse;

use alloc::string::String;

use cadroue_workbench::atelier::AtelierEntrance;
use cadroue_workbench::atelier::contract::AtelierContract as _;
use cadroue_workbench::lading::LadingEntrance as WorkbenchEntrance;
use cadroue_workbench::lading::contract::{
    LadingContract as _, LadingRack, LadingReading, LadingRefusal, LadingSelection,
};
use cadroue_workbench::quire::QuireEntrance as QuireWork;
use cadroue_workbench::quire::contract::QuireContract as _;

use crate::conduct::contract::ConductSession;
use crate::conduct::{conduct_paths_read, conduct_slice_read, conduct_wide_read};
use crate::lading::contract::{LadingReadingSink, LadingSelectionSink, LadingSelectionView};
use crate::lading::parse::LadingReason;

#[unsafe(no_mangle)]
pub unsafe extern "system" fn lading_board_read(
    conduct_session: *const ConductSession,
    lading_tab: *const [u8; 16],
    conduct_context: isize,
    lading_sink: LadingReadingSink,
) -> u8 {
    let (conduct_session, lading_tab) = (unsafe { &*conduct_session }, unsafe { *lading_tab });
    let lading_rack = match lading_rack_read(conduct_session, lading_tab) {
        Ok(lading_rack) => lading_rack,
        Err(lading_reason) => return parse::lading_reason_convert(lading_reason),
    };
    let lading_result = WorkbenchEntrance.lading_read(lading_rack, lading_tab);
    unsafe { lading_reading_send(lading_result, conduct_context, lading_sink) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn lading_drop_check(
    conduct_session: *const ConductSession,
    lading_tab: *const [u8; 16],
    lading_units: *const u16,
    lading_lengths: *const usize,
    lading_count: usize,
) -> u8 {
    let (conduct_session, lading_tab) = (unsafe { &*conduct_session }, unsafe { *lading_tab });
    let lading_rack = match lading_rack_read(conduct_session, lading_tab) {
        Ok(lading_rack) => lading_rack,
        Err(lading_reason) => return parse::lading_reason_convert(lading_reason),
    };
    let lading_paths = unsafe { conduct_paths_read(lading_units, lading_lengths, lading_count) };
    let lading_clean_paths = parse::lading_items_filter(lading_paths.iter().map(String::as_str));
    if !lading_clean_paths.is_empty()
        && WorkbenchEntrance.lading_drop_check(lading_rack, lading_tab, &lading_clean_paths)
    {
        1
    } else {
        2
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn lading_entrance_add(
    conduct_session: *mut ConductSession,
    lading_tab: *const [u8; 16],
    lading_units: *const u16,
    lading_lengths: *const usize,
    lading_count: usize,
    conduct_context: isize,
    lading_sink: LadingReadingSink,
    lading_addition_flag: *mut u8,
) -> u8 {
    let (conduct_session, lading_tab) = (unsafe { &mut *conduct_session }, unsafe { *lading_tab });
    unsafe { *lading_addition_flag = 0 };
    if let Err(lading_reason) = lading_rack_read(conduct_session, lading_tab) {
        return parse::lading_reason_convert(lading_reason);
    }
    let lading_paths = unsafe { conduct_paths_read(lading_units, lading_lengths, lading_count) };
    let lading_clean_paths = parse::lading_items_filter(lading_paths.iter().map(String::as_str));
    if lading_clean_paths.is_empty() {
        return parse::lading_reason_convert(LadingReason::LadingReasonEmptiness);
    }
    let lading_result = AtelierEntrance
        .lading_add(
            &mut conduct_session.conduct_atelier,
            lading_tab,
            &lading_clean_paths,
            conduct_session.conduct_gate.as_deref(),
        )
        .map(|lading_result| {
            lading_result.map(|(lading_reading, lading_flag)| {
                unsafe { *lading_addition_flag = lading_flag.into() };
                lading_reading
            })
        });
    unsafe { lading_reading_send(lading_result, conduct_context, lading_sink) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn lading_entrance_remove(
    conduct_session: *mut ConductSession,
    lading_tab: *const [u8; 16],
    lading_numbers: *const u64,
    lading_count: usize,
    conduct_context: isize,
    lading_sink: LadingReadingSink,
) -> u8 {
    let (conduct_session, lading_tab) = (unsafe { &mut *conduct_session }, unsafe { *lading_tab });
    if let Err(lading_reason) = lading_rack_read(conduct_session, lading_tab) {
        return parse::lading_reason_convert(lading_reason);
    }
    let lading_numbers = unsafe { conduct_slice_read(lading_numbers, lading_count) };
    if lading_numbers.is_empty() {
        return parse::lading_reason_convert(LadingReason::LadingReasonEmptiness);
    }
    let lading_result = AtelierEntrance.lading_remove(
        &mut conduct_session.conduct_atelier,
        lading_tab,
        lading_numbers,
        conduct_session.conduct_gate.as_deref(),
    );
    unsafe { lading_reading_send(lading_result, conduct_context, lading_sink) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn lading_entrance_clear(
    conduct_session: *mut ConductSession,
    lading_tab: *const [u8; 16],
    conduct_context: isize,
    lading_sink: LadingReadingSink,
) -> u8 {
    let (conduct_session, lading_tab) = (unsafe { &mut *conduct_session }, unsafe { *lading_tab });
    if let Err(lading_reason) = lading_rack_read(conduct_session, lading_tab) {
        return parse::lading_reason_convert(lading_reason);
    }
    let lading_result = AtelierEntrance.lading_clear(
        &mut conduct_session.conduct_atelier,
        lading_tab,
        conduct_session.conduct_gate.as_deref(),
    );
    unsafe { lading_reading_send(lading_result, conduct_context, lading_sink) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn lading_pending_clear(
    conduct_session: *mut ConductSession,
    lading_tab: *const [u8; 16],
) -> u8 {
    let (conduct_session, lading_tab) = (unsafe { &mut *conduct_session }, unsafe { *lading_tab });
    let lading_rack = match lading_rack_seek(conduct_session, lading_tab) {
        Ok(lading_rack) => lading_rack,
        Err(lading_reason) => return parse::lading_reason_convert(lading_reason),
    };
    WorkbenchEntrance.lading_pending_clear(lading_rack, lading_tab);
    1
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn lading_selection_read(
    conduct_session: *const ConductSession,
    lading_tab: *const [u8; 16],
    conduct_context: isize,
    lading_sink: LadingSelectionSink,
) -> u8 {
    let (conduct_session, lading_tab) = (unsafe { &*conduct_session }, unsafe { *lading_tab });
    let lading_rack = match lading_rack_read(conduct_session, lading_tab) {
        Ok(lading_rack) => lading_rack,
        Err(lading_reason) => return parse::lading_reason_convert(lading_reason),
    };
    let lading_selection = WorkbenchEntrance.lading_selection_read(lading_rack, lading_tab);
    let lading_preview =
        crate::conduct::conduct_option_read(lading_selection.lading_preview.as_deref());
    let lading_view = LadingSelectionView {
        lading_numbers: lading_selection.lading_selection.as_ptr(),
        lading_number_count: lading_selection.lading_selection.len(),
        lading_preview_presence: lading_preview.conduct_presence,
        lading_preview_bytes: lading_preview.conduct_value.as_ptr(),
        lading_preview_length: lading_preview.conduct_value.len(),
    };
    unsafe { lading_sink(conduct_context, &lading_view) };
    1
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn lading_selection_save(
    conduct_session: *mut ConductSession,
    lading_tab: *const [u8; 16],
    lading_numbers: *const u64,
    lading_count: usize,
    lading_preview_presence: u8,
    lading_preview_units: *const u16,
    lading_preview_length: usize,
) -> u8 {
    let (conduct_session, lading_tab) = (unsafe { &mut *conduct_session }, unsafe { *lading_tab });
    let lading_rack = match lading_rack_seek(conduct_session, lading_tab) {
        Ok(lading_rack) => lading_rack,
        Err(lading_reason) => return parse::lading_reason_convert(lading_reason),
    };
    let lading_selection = LadingSelection {
        lading_selection: unsafe { conduct_slice_read(lading_numbers, lading_count) }.to_vec(),
        lading_preview: (lading_preview_presence != 0)
            .then(|| unsafe { conduct_wide_read(lading_preview_units, lading_preview_length) }),
    };
    WorkbenchEntrance.lading_selection_save(lading_rack, lading_tab, lading_selection);
    1
}

fn lading_rack_read(
    conduct_session: &ConductSession,
    lading_tab: [u8; 16],
) -> Result<&LadingRack, LadingReason> {
    parse::lading_tab_check(
        QuireWork.quire_kind_read(&conduct_session.conduct_atelier.atelier_quire, lading_tab),
    )?;
    Ok(&conduct_session.conduct_atelier.lading_rack)
}

fn lading_rack_seek(
    conduct_session: &mut ConductSession,
    lading_tab: [u8; 16],
) -> Result<&mut LadingRack, LadingReason> {
    parse::lading_tab_check(
        QuireWork.quire_kind_read(&conduct_session.conduct_atelier.atelier_quire, lading_tab),
    )?;
    Ok(&mut conduct_session.conduct_atelier.lading_rack)
}

unsafe fn lading_reading_send(
    lading_result: Result<Option<LadingReading>, LadingRefusal>,
    conduct_context: isize,
    lading_sink: LadingReadingSink,
) -> u8 {
    let lading_reading = match lading_result {
        Ok(Some(lading_reading)) => lading_reading,
        Ok(None) => return 2,
        Err(_) => return parse::lading_reason_convert(LadingReason::LadingReasonUnavailability),
    };
    let lading_entries = parse::lading_entries_convert(&lading_reading.lading_reading_entries);
    let lading_number = crate::conduct::conduct_option_read(lading_reading.lading_reading_number);
    let lading_view = contract::LadingReadingView {
        lading_number_presence: lading_number.conduct_presence,
        lading_number: lading_number.conduct_value,
        lading_entries: lading_entries.as_ptr(),
        lading_entry_count: lading_entries.len(),
    };
    unsafe { lading_sink(conduct_context, &lading_view) };
    1
}
