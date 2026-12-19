pub mod contract;
mod course;

use alloc::vec::Vec;

use cadroue_workbench::covey::CoveyEntrance as WorkbenchEntrance;
use cadroue_workbench::covey::contract::{
    CoveyContract as _, CoveyEdit, CoveyGroup, CoveyReason, CoveySetting,
};
use cadroue_workbench::lading::LadingEntrance as LadingWork;
use cadroue_workbench::lading::contract::LadingContract as _;
use cadroue_workbench::quire::QuireEntrance as QuireWork;
use cadroue_workbench::quire::contract::QuireContract as _;

use crate::conduct::contract::ConductSession;
use crate::conduct::{conduct_paths_read, conduct_wide_read};
use crate::covey::contract::{CoveyBoardSink, CoveyGroupSink};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn covey_board_read(
    conduct_session: *const ConductSession,
    covey_tab: *const [u8; 16],
    conduct_context: isize,
    covey_sink: CoveyBoardSink,
) -> u8 {
    let (conduct_session, covey_tab) = (unsafe { &*conduct_session }, unsafe { *covey_tab });
    if let Err(covey_reason) = covey_tab_check(conduct_session, covey_tab) {
        return course::covey_reason_convert(covey_reason);
    }
    let covey_board =
        WorkbenchEntrance.covey_read(&conduct_session.conduct_atelier.covey_session, covey_tab);
    let (covey_group_items, covey_path_lists): (Vec<_>, Vec<_>) = covey_board
        .covey_board_group
        .iter()
        .map(covey_group_build)
        .unzip();
    unsafe {
        course::covey_board_send(
            &covey_board,
            &covey_group_items,
            conduct_context,
            covey_sink,
        )
    };
    drop(covey_path_lists);
    1
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn covey_group_create(
    conduct_session: *mut ConductSession,
    covey_tab: *const [u8; 16],
    covey_source_presence: u8,
    covey_source: *const [u8; 16],
    covey_name_units: *const u16,
    covey_name_length: usize,
    covey_units: *const u16,
    covey_lengths: *const usize,
    covey_count: usize,
    conduct_context: isize,
    covey_sink: CoveyGroupSink,
) -> u8 {
    let (conduct_session, covey_tab) = (unsafe { &mut *conduct_session }, unsafe { *covey_tab });
    if let Err(covey_reason) = covey_tab_check(conduct_session, covey_tab) {
        return course::covey_reason_convert(covey_reason);
    }
    let covey_source = (covey_source_presence != 0).then(|| unsafe { *covey_source });
    let covey_name = unsafe { conduct_wide_read(covey_name_units, covey_name_length) };
    let covey_paths = unsafe { conduct_paths_read(covey_units, covey_lengths, covey_count) };
    let covey_result = course::covey_word_check(&covey_name).and_then(|covey_title| {
        course::covey_paths_check(&covey_paths).and_then(|covey_clean_paths| {
            WorkbenchEntrance.covey_group_create(
                &mut conduct_session.conduct_atelier.covey_session,
                covey_tab,
                covey_source,
                covey_title,
                &covey_clean_paths,
            )
        })
    });
    match covey_result {
        Ok(covey_group) => {
            let (covey_item, covey_path_items) = covey_group_build(&covey_group);
            unsafe { covey_sink(conduct_context, &covey_item) };
            drop(covey_path_items);
            1
        }
        Err(covey_reason) => course::covey_reason_convert(covey_reason),
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn covey_group_insert(
    conduct_session: *mut ConductSession,
    covey_tab: *const [u8; 16],
    covey_group_id: *const [u8; 16],
    covey_index: usize,
    covey_units: *const u16,
    covey_lengths: *const usize,
    covey_count: usize,
) -> u8 {
    let covey_paths = unsafe { conduct_paths_read(covey_units, covey_lengths, covey_count) };
    let covey_clean_paths = match course::covey_paths_check(&covey_paths) {
        Ok(covey_clean_paths) => covey_clean_paths,
        Err(covey_reason) => return course::covey_reason_convert(covey_reason),
    };
    let covey_edit = Ok(CoveyEdit::CoveyInsertEdit {
        covey_edit_group: unsafe { *covey_group_id },
        covey_edit_index: covey_index,
        covey_edit_paths: &covey_clean_paths,
    });
    unsafe { covey_edit_apply(conduct_session, covey_tab, covey_edit) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn covey_group_move(
    conduct_session: *mut ConductSession,
    covey_tab: *const [u8; 16],
    covey_source_id: *const [u8; 16],
    covey_target_id: *const [u8; 16],
    covey_path_units: *const u16,
    covey_path_length: usize,
    covey_index: usize,
) -> u8 {
    let covey_path = unsafe { conduct_wide_read(covey_path_units, covey_path_length) };
    let covey_edit =
        course::covey_word_check(&covey_path).map(|covey_item| CoveyEdit::CoveyMoveEdit {
            covey_edit_source: unsafe { *covey_source_id },
            covey_edit_target: unsafe { *covey_target_id },
            covey_edit_path: covey_item,
            covey_edit_index: covey_index,
        });
    unsafe { covey_edit_apply(conduct_session, covey_tab, covey_edit) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn covey_group_update(
    conduct_session: *mut ConductSession,
    covey_tab: *const [u8; 16],
    covey_group_id: *const [u8; 16],
    covey_name_units: *const u16,
    covey_name_length: usize,
) -> u8 {
    let covey_name = unsafe { conduct_wide_read(covey_name_units, covey_name_length) };
    let covey_edit =
        course::covey_word_check(&covey_name).map(|covey_item| CoveyEdit::CoveyUpdateEdit {
            covey_edit_group: unsafe { *covey_group_id },
            covey_edit_name: covey_item,
        });
    unsafe { covey_edit_apply(conduct_session, covey_tab, covey_edit) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn covey_group_delete(
    conduct_session: *mut ConductSession,
    covey_tab: *const [u8; 16],
    covey_group_id: *const [u8; 16],
) -> u8 {
    let covey_edit = Ok(CoveyEdit::CoveyDeleteEdit {
        covey_edit_group: unsafe { *covey_group_id },
    });
    unsafe { covey_edit_apply(conduct_session, covey_tab, covey_edit) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn covey_path_remove(
    conduct_session: *mut ConductSession,
    covey_tab: *const [u8; 16],
    covey_group_id: *const [u8; 16],
    covey_path_units: *const u16,
    covey_path_length: usize,
) -> u8 {
    let covey_path = unsafe { conduct_wide_read(covey_path_units, covey_path_length) };
    let covey_edit =
        course::covey_word_check(&covey_path).map(|covey_item| CoveyEdit::CoveyRemoveEdit {
            covey_edit_group: unsafe { *covey_group_id },
            covey_edit_path: covey_item,
        });
    unsafe { covey_edit_apply(conduct_session, covey_tab, covey_edit) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn covey_mode_set(
    conduct_session: *mut ConductSession,
    covey_tab: *const [u8; 16],
    covey_mode: u8,
) -> u8 {
    let covey_setting = course::covey_mode_parse(covey_mode).map(CoveySetting::CoveyModeSetting);
    unsafe { covey_setting_apply(conduct_session, covey_tab, covey_setting) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn covey_criterion_set(
    conduct_session: *mut ConductSession,
    covey_tab: *const [u8; 16],
    covey_criterion: u8,
) -> u8 {
    let covey_setting =
        course::covey_criterion_parse(covey_criterion).map(CoveySetting::CoveyCriterionSetting);
    unsafe { covey_setting_apply(conduct_session, covey_tab, covey_setting) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn covey_naming_set(
    conduct_session: *mut ConductSession,
    covey_tab: *const [u8; 16],
    covey_naming: u8,
) -> u8 {
    let covey_setting =
        course::covey_naming_parse(covey_naming).map(CoveySetting::CoveyNamingSetting);
    unsafe { covey_setting_apply(conduct_session, covey_tab, covey_setting) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn covey_group_resolve(
    conduct_session: *mut ConductSession,
    covey_tab: *const [u8; 16],
    covey_criterion: u8,
) -> u8 {
    let covey_setting =
        course::covey_criterion_parse(covey_criterion).map(CoveySetting::CoveyResolveSetting);
    unsafe { covey_setting_apply(conduct_session, covey_tab, covey_setting) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn covey_group_sort(
    conduct_session: *mut ConductSession,
    covey_tab: *const [u8; 16],
) -> u8 {
    unsafe { covey_edit_apply(conduct_session, covey_tab, Ok(CoveyEdit::CoveySortEdit)) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn covey_tab_sync(
    conduct_session: *mut ConductSession,
    covey_tab: *const [u8; 16],
) -> u8 {
    unsafe {
        covey_setting_apply(
            conduct_session,
            covey_tab,
            Ok(CoveySetting::CoveySyncSetting),
        )
    }
}

unsafe fn covey_edit_apply(
    conduct_session: *mut ConductSession,
    covey_tab: *const [u8; 16],
    covey_edit: Result<CoveyEdit<'_>, CoveyReason>,
) -> u8 {
    let (conduct_session, covey_tab) = (unsafe { &mut *conduct_session }, unsafe { *covey_tab });
    course::covey_flag_convert((|| {
        covey_tab_check(conduct_session, covey_tab)?;
        WorkbenchEntrance.covey_edit_apply(
            &mut conduct_session.conduct_atelier.covey_session,
            covey_tab,
            covey_edit?,
        )
    })())
}

unsafe fn covey_setting_apply(
    conduct_session: *mut ConductSession,
    covey_tab: *const [u8; 16],
    covey_setting: Result<CoveySetting<'_>, CoveyReason>,
) -> u8 {
    let (conduct_session, covey_tab) = (unsafe { &mut *conduct_session }, unsafe { *covey_tab });
    course::covey_flag_convert((|| {
        covey_tab_check(conduct_session, covey_tab)?;
        let covey_setting = covey_setting?;
        let covey_reading = LadingWork
            .lading_read(&conduct_session.conduct_atelier.lading_rack, covey_tab)
            .map_err(|_| CoveyReason::CoveyReasonUnavailability)?;
        WorkbenchEntrance.covey_setting_apply(
            &mut conduct_session.conduct_atelier.covey_session,
            covey_tab,
            covey_setting,
            covey_reading.as_ref(),
        )
    })())
}

fn covey_tab_check(
    conduct_session: &ConductSession,
    covey_tab: [u8; 16],
) -> Result<(), CoveyReason> {
    course::covey_tab_check(
        QuireWork.quire_kind_read(&conduct_session.conduct_atelier.atelier_quire, covey_tab),
    )
}

fn covey_group_build(
    covey_group: &CoveyGroup,
) -> (
    contract::CoveyGroupItem,
    Vec<crate::conduct::ConductStringItem>,
) {
    let covey_paths = crate::conduct::conduct_array_read(&covey_group.covey_group_path);
    (
        contract::CoveyGroupItem {
            covey_group_id: covey_group.covey_group_id,
            covey_name_bytes: covey_group.covey_group_name.as_ptr(),
            covey_name_length: covey_group.covey_group_name.len(),
            covey_group_paths: covey_paths.as_ptr(),
            covey_path_count: covey_paths.len(),
        },
        covey_paths,
    )
}
