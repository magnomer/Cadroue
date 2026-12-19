pub mod contract;
mod convert;

use alloc::{string::String, vec::Vec};

use cadroue_workbench::atelier::{AtelierEntrance, contract::AtelierContract as _};
use cadroue_workbench::preference::PreferenceEntrance as WorkbenchEntrance;
use cadroue_workbench::preference::contract::{
    PreferenceContract as _, PreferenceRefusal, PreferenceStartupStatus,
};

use crate::conduct::contract::{ConductSession, ConductStringSink};
use crate::conduct::{
    ConductStringItem, conduct_string_build, conduct_string_send, conduct_wide_read,
};
use crate::troupe::contract::{
    TroupeCleanupItem, TroupeCleanupSink, TroupeCommitSink, TroupeContract, TroupeLocationItem,
    TroupeLocationSink, TroupeNoticeItem, TroupeNoticeSink, TroupeSnapshotInput,
    TroupeSnapshotSink,
};
use crate::troupe::convert::{
    troupe_cleanup_format, troupe_commit_send, troupe_notice_write, troupe_refusal_format,
    troupe_snapshot_parse, troupe_snapshot_send, troupe_verb_parse, troupe_verb_write,
};

pub struct TroupeEntrance;

impl TroupeContract for TroupeEntrance {
    fn troupe_startup_run(
        &self,
        conduct_session: &mut ConductSession,
    ) -> Result<PreferenceStartupStatus, PreferenceRefusal> {
        AtelierEntrance.atelier_startup_run(&mut conduct_session.conduct_atelier)
    }
}

pub(super) unsafe fn troupe_wide_read(troupe_unit: *const u16, troupe_length: usize) -> String {
    unsafe { conduct_wide_read(troupe_unit, troupe_length) }
}

pub(super) fn troupe_string_build(troupe_value: &str) -> ConductStringItem {
    conduct_string_build(troupe_value)
}

unsafe fn troupe_detail_send(
    troupe_reply: (u8, Option<String>),
    troupe_detail_context: isize,
    troupe_detail_sink: ConductStringSink,
) -> u8 {
    let (troupe_code, troupe_detail) = troupe_reply;
    if let Some(troupe_detail) = troupe_detail {
        unsafe { conduct_string_send(troupe_detail_context, troupe_detail_sink, &troupe_detail) };
    }
    troupe_code
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn troupe_course_start(
    conduct_session: *mut ConductSession,
    troupe_detail_context: isize,
    troupe_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    match WorkbenchEntrance
        .preference_course_start(&mut conduct_session.conduct_atelier.atelier_preference)
    {
        Ok(true) => 1,
        Ok(false) => 2,
        Err(troupe_refusal) => unsafe {
            troupe_detail_send(
                troupe_refusal_format(troupe_refusal),
                troupe_detail_context,
                troupe_detail_sink,
            )
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn troupe_snapshot_read(
    conduct_session: *const ConductSession,
    troupe_context: isize,
    troupe_sink: TroupeSnapshotSink,
    troupe_detail_context: isize,
    troupe_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &*conduct_session };
    match WorkbenchEntrance
        .preference_snapshot_read(&conduct_session.conduct_atelier.atelier_preference)
    {
        Ok(troupe_snapshot) => {
            unsafe { troupe_snapshot_send(&troupe_snapshot, troupe_context, troupe_sink) };
            1
        }
        Err(troupe_refusal) => unsafe {
            troupe_detail_send(
                troupe_refusal_format(troupe_refusal),
                troupe_detail_context,
                troupe_detail_sink,
            )
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn troupe_draft_read(
    conduct_session: *const ConductSession,
    troupe_context: isize,
    troupe_sink: TroupeSnapshotSink,
    troupe_detail_context: isize,
    troupe_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &*conduct_session };
    match WorkbenchEntrance
        .preference_draft_read(&conduct_session.conduct_atelier.atelier_preference)
    {
        Ok(troupe_snapshot) => {
            unsafe { troupe_snapshot_send(&troupe_snapshot, troupe_context, troupe_sink) };
            1
        }
        Err(troupe_refusal) => unsafe {
            troupe_detail_send(
                troupe_refusal_format(troupe_refusal),
                troupe_detail_context,
                troupe_detail_sink,
            )
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn troupe_draft_set(
    conduct_session: *mut ConductSession,
    troupe_input: *const TroupeSnapshotInput,
    troupe_detail_context: isize,
    troupe_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let troupe_snapshot = unsafe { troupe_snapshot_parse(&*troupe_input) };
    match WorkbenchEntrance.preference_draft_set(
        &mut conduct_session.conduct_atelier.atelier_preference,
        troupe_snapshot,
    ) {
        Ok(true) => 1,
        Ok(false) => 2,
        Err(troupe_refusal) => unsafe {
            troupe_detail_send(
                troupe_refusal_format(troupe_refusal),
                troupe_detail_context,
                troupe_detail_sink,
            )
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn troupe_course_commit(
    conduct_session: *mut ConductSession,
    troupe_context: isize,
    troupe_sink: TroupeCommitSink,
    troupe_detail_context: isize,
    troupe_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    match AtelierEntrance.preference_course_commit(
        &mut conduct_session.conduct_atelier,
        conduct_session.conduct_gate.as_deref(),
    ) {
        Ok(troupe_reading) => {
            unsafe { troupe_commit_send(troupe_reading, troupe_context, troupe_sink) };
            1
        }
        Err(troupe_refusal) => unsafe {
            troupe_detail_send(
                troupe_refusal_format(troupe_refusal),
                troupe_detail_context,
                troupe_detail_sink,
            )
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn troupe_course_cancel(
    conduct_session: *mut ConductSession,
    troupe_detail_context: isize,
    troupe_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    match WorkbenchEntrance
        .preference_course_cancel(&mut conduct_session.conduct_atelier.atelier_preference)
    {
        Ok(()) => 1,
        Err(troupe_refusal) => unsafe {
            troupe_detail_send(
                troupe_refusal_format(troupe_refusal),
                troupe_detail_context,
                troupe_detail_sink,
            )
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn troupe_course_close(conduct_session: *mut ConductSession) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    u8::from(
        WorkbenchEntrance
            .preference_course_close(&mut conduct_session.conduct_atelier.atelier_preference),
    )
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn troupe_location_read(
    conduct_session: *const ConductSession,
    troupe_context: isize,
    troupe_sink: TroupeLocationSink,
    troupe_detail_context: isize,
    troupe_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &*conduct_session };
    match WorkbenchEntrance
        .preference_workspace_read(&conduct_session.conduct_atelier.atelier_preference)
    {
        Ok(troupe_summary) => {
            let troupe_reading = &troupe_summary.preference_workspace_reading;
            let troupe_item = TroupeLocationItem {
                troupe_default_root: conduct_string_build(
                    &troupe_reading.preference_workspace_default,
                ),
                troupe_effective_root: conduct_string_build(
                    &troupe_reading.preference_effective_root,
                ),
                troupe_apply_status: u8::from(troupe_reading.preference_apply_status),
                troupe_running_status: u8::from(troupe_summary.preference_workspace_running),
            };
            unsafe { troupe_sink(troupe_context, &troupe_item) };
            1
        }
        Err(troupe_refusal) => unsafe {
            troupe_detail_send(
                troupe_cleanup_format(troupe_refusal),
                troupe_detail_context,
                troupe_detail_sink,
            )
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn troupe_cleanup_run(
    conduct_session: *const ConductSession,
    troupe_verb: u8,
    troupe_confirmation_flag: u8,
    troupe_context: isize,
    troupe_sink: TroupeCleanupSink,
    troupe_detail_context: isize,
    troupe_detail_sink: ConductStringSink,
) -> u8 {
    let Some(troupe_action) = troupe_verb_parse(troupe_verb) else {
        return 22;
    };
    if troupe_confirmation_flag == 0 {
        return 3;
    }
    let conduct_session = unsafe { &*conduct_session };
    match WorkbenchEntrance.preference_cleanup_run(
        &conduct_session.conduct_atelier.atelier_preference,
        troupe_action,
    ) {
        Ok(troupe_outcome) => {
            let troupe_item = TroupeCleanupItem {
                troupe_result_verb: troupe_verb_write(troupe_outcome.premises_result_verb),
                troupe_removed_count: troupe_outcome.premises_removed_count,
            };
            unsafe { troupe_sink(troupe_context, &troupe_item) };
            1
        }
        Err(troupe_refusal) => unsafe {
            troupe_detail_send(
                troupe_cleanup_format(troupe_refusal),
                troupe_detail_context,
                troupe_detail_sink,
            )
        },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn troupe_notice_remove(
    conduct_session: *mut ConductSession,
    troupe_context: isize,
    troupe_sink: TroupeNoticeSink,
) {
    let conduct_session = unsafe { &mut *conduct_session };
    let troupe_notice_list =
        AtelierEntrance.atelier_notice_remove(&mut conduct_session.conduct_atelier);
    let troupe_items: Vec<TroupeNoticeItem> = troupe_notice_list
        .iter()
        .map(|troupe_notice| {
            let (troupe_notice_kind, troupe_detail) = troupe_notice_write(troupe_notice);
            TroupeNoticeItem {
                troupe_notice_kind,
                troupe_notice_detail: conduct_string_build(troupe_detail),
            }
        })
        .collect();
    unsafe { troupe_sink(troupe_context, troupe_items.as_ptr(), troupe_items.len()) };
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn troupe_developer_toggle(
    conduct_session: *mut ConductSession,
    troupe_developer_status: *mut u8,
    troupe_context: isize,
    troupe_sink: TroupeCommitSink,
    troupe_detail_context: isize,
    troupe_detail_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    match WorkbenchEntrance
        .preference_developer_toggle(&mut conduct_session.conduct_atelier.atelier_preference)
    {
        Ok((troupe_flag, troupe_reading)) => {
            unsafe { *troupe_developer_status = u8::from(troupe_flag) };
            unsafe { troupe_commit_send(troupe_reading, troupe_context, troupe_sink) };
            1
        }
        Err(troupe_refusal) => unsafe {
            troupe_detail_send(
                troupe_refusal_format(troupe_refusal),
                troupe_detail_context,
                troupe_detail_sink,
            )
        },
    }
}
