pub mod contract;

use alloc::vec::Vec;

use cadroue_workbench::spectrum::SpectrumEntrance as WorkbenchEntrance;
use cadroue_workbench::spectrum::contract::{
    SpectrumCollection, SpectrumContract as _, SpectrumRefusal,
};

use crate::conduct::contract::{ConductSession, ConductStringSink};
use crate::conduct::{
    ConductStringItem, conduct_array_read, conduct_string_build, conduct_string_send,
    conduct_wide_read,
};
use crate::spectrum::contract::{
    SpectrumCollectionItem, SpectrumCollectionSink, SpectrumColorsItem, SpectrumColorsSink,
    SpectrumEntryItem,
};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn spectrum_collection_read(
    conduct_session: *const ConductSession,
    spectrum_context: isize,
    spectrum_sink: SpectrumCollectionSink,
) {
    let conduct_session = unsafe { &*conduct_session };
    if let Ok(spectrum_collection) = WorkbenchEntrance
        .spectrum_collection_read(&conduct_session.conduct_atelier.atelier_spectrum)
    {
        unsafe {
            spectrum_collection_send(&spectrum_collection, spectrum_context, spectrum_sink);
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn spectrum_colors_read(
    conduct_session: *const ConductSession,
    spectrum_key: *const u16,
    spectrum_key_length: usize,
    spectrum_context: isize,
    spectrum_sink: SpectrumColorsSink,
) {
    let conduct_session = unsafe { &*conduct_session };
    let spectrum_key = unsafe { conduct_wide_read(spectrum_key, spectrum_key_length) };
    if let Ok(spectrum_colors) = WorkbenchEntrance.spectrum_colors_read(
        &conduct_session.conduct_atelier.atelier_spectrum,
        &spectrum_key,
    ) {
        let spectrum_color_items = conduct_array_read(&spectrum_colors);
        let spectrum_item = SpectrumColorsItem {
            spectrum_color_pointer: spectrum_color_items.as_ptr(),
            spectrum_color_count: spectrum_color_items.len(),
        };
        unsafe { spectrum_sink(spectrum_context, &spectrum_item) };
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn spectrum_file_import(
    conduct_session: *const ConductSession,
    spectrum_source: *const u16,
    spectrum_source_length: usize,
    spectrum_result_context: isize,
    spectrum_result_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &*conduct_session };
    let spectrum_source = unsafe { conduct_wide_read(spectrum_source, spectrum_source_length) };
    match WorkbenchEntrance.spectrum_file_import(
        &conduct_session.conduct_atelier.atelier_spectrum,
        &spectrum_source,
    ) {
        Ok(spectrum_key) => {
            unsafe {
                conduct_string_send(spectrum_result_context, spectrum_result_sink, &spectrum_key);
            }
            1
        }
        Err(spectrum_refusal) => match spectrum_refusal {
            SpectrumRefusal::SpectrumRefusalValidity => 2,
            SpectrumRefusal::SpectrumRefusalReservation => 3,
            SpectrumRefusal::SpectrumRefusalAbsence => 4,
            SpectrumRefusal::SpectrumRefusalStorage(_) => 5,
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn spectrum_file_export(
    conduct_session: *const ConductSession,
    spectrum_key: *const u16,
    spectrum_key_length: usize,
    spectrum_target: *const u16,
    spectrum_target_length: usize,
    spectrum_detail_context: isize,
    spectrum_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &*conduct_session };
    let spectrum_key = unsafe { conduct_wide_read(spectrum_key, spectrum_key_length) };
    let spectrum_target = unsafe { conduct_wide_read(spectrum_target, spectrum_target_length) };
    match WorkbenchEntrance.spectrum_file_export(
        &conduct_session.conduct_atelier.atelier_spectrum,
        &spectrum_key,
        &spectrum_target,
    ) {
        Ok(()) => 1,
        Err(spectrum_refusal) => unsafe {
            spectrum_refusal_send(
                spectrum_refusal,
                spectrum_detail_context,
                spectrum_detail_sink,
            )
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn spectrum_entry_remove(
    conduct_session: *const ConductSession,
    spectrum_key: *const u16,
    spectrum_key_length: usize,
    spectrum_detail_context: isize,
    spectrum_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &*conduct_session };
    let spectrum_key = unsafe { conduct_wide_read(spectrum_key, spectrum_key_length) };
    match WorkbenchEntrance.spectrum_entry_remove(
        &conduct_session.conduct_atelier.atelier_spectrum,
        &spectrum_key,
    ) {
        Ok(()) => 1,
        Err(spectrum_refusal) => unsafe {
            spectrum_refusal_send(
                spectrum_refusal,
                spectrum_detail_context,
                spectrum_detail_sink,
            )
        },
    }
}

unsafe fn spectrum_collection_send(
    spectrum_collection: &SpectrumCollection,
    spectrum_context: isize,
    spectrum_sink: SpectrumCollectionSink,
) {
    let spectrum_color_lists: Vec<Vec<ConductStringItem>> = spectrum_collection
        .spectrum_collection_entries
        .iter()
        .map(|spectrum_entry| conduct_array_read(&spectrum_entry.spectrum_entry_colors))
        .collect();
    let spectrum_entry_items: Vec<SpectrumEntryItem> = spectrum_collection
        .spectrum_collection_entries
        .iter()
        .zip(spectrum_color_lists.iter())
        .map(|(spectrum_entry, spectrum_colors)| SpectrumEntryItem {
            spectrum_entry_key: conduct_string_build(&spectrum_entry.spectrum_entry_key),
            spectrum_stock_flag: u8::from(spectrum_entry.spectrum_stock_flag),
            spectrum_removable_flag: u8::from(spectrum_entry.spectrum_removable_flag),
            spectrum_color_pointer: spectrum_colors.as_ptr(),
            spectrum_color_count: spectrum_colors.len(),
        })
        .collect();
    let spectrum_item = SpectrumCollectionItem {
        spectrum_collection_folder: conduct_string_build(
            &spectrum_collection.spectrum_collection_folder,
        ),
        spectrum_entry_pointer: spectrum_entry_items.as_ptr(),
        spectrum_entry_count: spectrum_entry_items.len(),
    };
    unsafe { spectrum_sink(spectrum_context, &spectrum_item) };
}

unsafe fn spectrum_refusal_send(
    spectrum_refusal: SpectrumRefusal,
    spectrum_detail_context: isize,
    spectrum_detail_sink: ConductStringSink,
) -> u8 {
    let (spectrum_code, spectrum_detail) = match spectrum_refusal {
        SpectrumRefusal::SpectrumRefusalValidity => (2, None),
        SpectrumRefusal::SpectrumRefusalReservation => (3, None),
        SpectrumRefusal::SpectrumRefusalAbsence => (4, None),
        SpectrumRefusal::SpectrumRefusalStorage(spectrum_detail) => (5, Some(spectrum_detail)),
    };
    if let Some(spectrum_detail) = spectrum_detail {
        unsafe {
            conduct_string_send(
                spectrum_detail_context,
                spectrum_detail_sink,
                &spectrum_detail,
            )
        };
    }
    spectrum_code
}
