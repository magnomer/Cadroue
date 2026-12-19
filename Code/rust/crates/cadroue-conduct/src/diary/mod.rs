pub mod contract;

use alloc::vec::Vec;

use cadroue_workbench::diary::DiaryEntrance as WorkbenchEntrance;
use cadroue_workbench::diary::contract::{
    DiaryContract as _, DiaryEntry, DiaryExit, DiaryFile, DiaryKind, DiaryRefusal,
};

use crate::conduct::contract::{ConductSession, ConductStringSink};
use crate::conduct::{
    ConductStringItem, conduct_string_build, conduct_string_send, conduct_wide_read,
};
use crate::diary::contract::{
    DiaryEntriesItem, DiaryEntriesSink, DiaryEntryItem, DiaryExitItem, DiaryFileItem,
    DiaryFilesItem, DiaryFilesSink,
};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn diary_entries_read(
    conduct_session: *const ConductSession,
    diary_since_sequence: u64,
    diary_max_count: usize,
    diary_context: isize,
    diary_sink: DiaryEntriesSink,
) {
    let conduct_session = unsafe { &*conduct_session };
    let diary_entries = WorkbenchEntrance.diary_entries_read(
        &conduct_session.conduct_atelier.atelier_diary,
        diary_since_sequence,
        diary_max_count,
    );
    unsafe { diary_entries_send(&diary_entries, diary_context, diary_sink) };
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn diary_files_read(
    conduct_session: *const ConductSession,
    diary_context: isize,
    diary_sink: DiaryFilesSink,
    diary_detail_context: isize,
    diary_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &*conduct_session };
    match WorkbenchEntrance.diary_files_read(&conduct_session.conduct_atelier.atelier_diary) {
        Ok(diary_files) => {
            unsafe { diary_files_send(&diary_files, diary_context, diary_sink) };
            1
        }
        Err(diary_refusal) => unsafe {
            diary_refusal_send(diary_refusal, diary_detail_context, diary_detail_sink)
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn diary_file_read(
    conduct_session: *const ConductSession,
    diary_path: *const u16,
    diary_path_length: usize,
    diary_result_context: isize,
    diary_result_sink: ConductStringSink,
    diary_detail_context: isize,
    diary_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &*conduct_session };
    let diary_path = unsafe { conduct_wide_read(diary_path, diary_path_length) };
    match WorkbenchEntrance
        .diary_file_read(&conduct_session.conduct_atelier.atelier_diary, &diary_path)
    {
        Ok(diary_content) => {
            unsafe {
                conduct_string_send(diary_result_context, diary_result_sink, &diary_content);
            }
            1
        }
        Err(diary_refusal) => unsafe {
            diary_refusal_send(diary_refusal, diary_detail_context, diary_detail_sink)
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn diary_folder_read(
    conduct_session: *const ConductSession,
    diary_result_context: isize,
    diary_result_sink: ConductStringSink,
) {
    let conduct_session = unsafe { &*conduct_session };
    let diary_folder =
        WorkbenchEntrance.diary_folder_read(&conduct_session.conduct_atelier.atelier_diary);
    unsafe { conduct_string_send(diary_result_context, diary_result_sink, &diary_folder) };
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn diary_verbosity_read(conduct_session: *const ConductSession) -> u8 {
    let conduct_session = unsafe { &*conduct_session };
    u8::from(WorkbenchEntrance.diary_verbosity_read(&conduct_session.conduct_atelier.atelier_diary))
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn diary_verbosity_set(
    conduct_session: *mut ConductSession,
    diary_verbose_flag: u8,
    diary_detail_context: isize,
    diary_detail_sink: ConductStringSink,
) -> u8 {
    let diary_atelier = &mut unsafe { &mut *conduct_session }.conduct_atelier;
    match WorkbenchEntrance.diary_verbosity_set(
        &mut diary_atelier.atelier_diary,
        &mut diary_atelier.atelier_preference,
        diary_verbose_flag != 0,
    ) {
        Ok(_) => 1,
        Err(diary_refusal) => unsafe {
            diary_refusal_send(diary_refusal, diary_detail_context, diary_detail_sink)
        },
    }
}

unsafe fn diary_refusal_send(
    diary_refusal: DiaryRefusal,
    diary_detail_context: isize,
    diary_detail_sink: ConductStringSink,
) -> u8 {
    let (diary_code, diary_detail) = match diary_refusal {
        DiaryRefusal::DiaryRefusalPath => (2, None),
        DiaryRefusal::DiaryReadRefusal(diary_detail) => (3, Some(diary_detail)),
        DiaryRefusal::DiaryWriteRefusal(diary_detail) => (4, Some(diary_detail)),
        DiaryRefusal::DiaryRefusalSetting => (5, None),
    };
    if let Some(diary_detail) = diary_detail {
        unsafe { conduct_string_send(diary_detail_context, diary_detail_sink, &diary_detail) };
    }
    diary_code
}

unsafe fn diary_entries_send(
    diary_entries: &[DiaryEntry],
    diary_context: isize,
    diary_sink: DiaryEntriesSink,
) {
    let diary_items: Vec<DiaryEntryItem> = diary_entries
        .iter()
        .map(|diary_entry| {
            let diary_detail_body = diary_entry.diary_entry_detail.as_deref().unwrap_or("");
            DiaryEntryItem {
                diary_entry_sequence: diary_entry.diary_entry_sequence,
                diary_entry_time: diary_entry.diary_entry_time,
                diary_entry_kind: match diary_entry.diary_entry_kind {
                    DiaryKind::DiaryKindInfo => 0,
                    DiaryKind::DiaryKindLoading => 1,
                    DiaryKind::DiaryKindCaution => 2,
                    DiaryKind::DiaryKindFault => 3,
                    DiaryKind::DiaryKindInteraction => 4,
                    DiaryKind::DiaryKindWork => 5,
                    DiaryKind::DiaryKindUi => 6,
                    DiaryKind::DiaryKindMedia => 7,
                },
                diary_entry_summary: conduct_string_build(&diary_entry.diary_entry_summary),
                diary_detail_flag: u8::from(diary_entry.diary_entry_detail.is_some()),
                diary_entry_detail: conduct_string_build(diary_detail_body),
                diary_span_flag: u8::from(diary_entry.diary_entry_span.is_some()),
                diary_entry_span: diary_entry.diary_entry_span.unwrap_or(0.0),
                diary_entry_exit: diary_exit_build(diary_entry.diary_entry_exit.as_ref()),
            }
        })
        .collect();
    let diary_batch = DiaryEntriesItem {
        diary_entry_pointer: diary_items.as_ptr(),
        diary_entry_count: diary_items.len(),
    };
    unsafe { diary_sink(diary_context, &diary_batch) };
}

fn diary_exit_build(diary_exit: Option<&DiaryExit>) -> DiaryExitItem {
    match diary_exit {
        Some(diary_exit) => {
            let diary_symbol_body = diary_exit.diary_exit_symbol.as_deref().unwrap_or("");
            DiaryExitItem {
                diary_exit_presence: 1,
                diary_exit_code: diary_exit.diary_exit_code,
                diary_exit_key: conduct_string_build(&diary_exit.diary_exit_key),
                diary_symbol_presence: u8::from(diary_exit.diary_exit_symbol.is_some()),
                diary_exit_symbol: conduct_string_build(diary_symbol_body),
                diary_exit_visibility: u8::from(diary_exit.diary_exit_visibility),
            }
        }
        None => DiaryExitItem {
            diary_exit_presence: 0,
            diary_exit_code: 0,
            diary_exit_key: ConductStringItem::default(),
            diary_symbol_presence: 0,
            diary_exit_symbol: ConductStringItem::default(),
            diary_exit_visibility: 0,
        },
    }
}

unsafe fn diary_files_send(
    diary_files: &[DiaryFile],
    diary_context: isize,
    diary_sink: DiaryFilesSink,
) {
    let diary_items: Vec<DiaryFileItem> = diary_files
        .iter()
        .map(|diary_file| DiaryFileItem {
            diary_file_name: conduct_string_build(&diary_file.diary_file_name),
            diary_file_path: conduct_string_build(&diary_file.diary_file_path),
        })
        .collect();
    let diary_batch = DiaryFilesItem {
        diary_file_pointer: diary_items.as_ptr(),
        diary_file_count: diary_items.len(),
    };
    unsafe { diary_sink(diary_context, &diary_batch) };
}
