pub mod contract;
mod notice;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use cadroue_workbench::atelier::AtelierEntrance;
use cadroue_workbench::atelier::contract::{
    AtelierCloseAnswer, AtelierContract as _, AtelierNotice, AtelierNoticePort, AtelierWake,
    AtelierWakeRelay,
};

use crate::conduct::contract::{
    ConductContract, ConductNoticeSink, ConductSession, ConductStringSink, ConductWakeSink,
};
use crate::conduct::notice::{chandler_notice_build, conduct_detector_build};
use crate::troupe::{TroupeEntrance, contract::TroupeContract as _};

#[derive(Default)]
pub struct ConductEntrance {
    conduct_sink: Option<(isize, ConductNoticeSink)>,
}

impl AtelierNoticePort for ConductEntrance {
    fn atelier_notice_send(&self, atelier_notice: AtelierNotice) {
        if let Some((conduct_context, conduct_notice)) = self.conduct_sink {
            unsafe { conduct_notice_send(&atelier_notice, conduct_context, conduct_notice) };
        }
    }
}

impl ConductContract for ConductEntrance {
    fn conduct_open(
        &self,
        conduct_port: Option<Arc<dyn AtelierNoticePort>>,
        conduct_wake: Option<AtelierWakeRelay>,
    ) -> ConductSession {
        let conduct_cell = AtelierEntrance.atelier_create();
        let conduct_deferral = AtelierEntrance.atelier_deferral_create();
        let conduct_gate = conduct_port
            .map(|conduct_port| Arc::new(AtelierEntrance.atelier_gate_create(conduct_port)));
        let conduct_atelier = AtelierEntrance.atelier_open(conduct_gate.clone(), conduct_wake);
        let mut conduct_session = ConductSession {
            conduct_atelier,
            conduct_cell,
            conduct_deferral,
            conduct_gate,
        };
        if let Ok(preference_status) = TroupeEntrance.troupe_startup_run(&mut conduct_session) {
            let _ = AtelierEntrance.atelier_startup_send(
                &mut conduct_session.conduct_atelier,
                &preference_status,
                conduct_session.conduct_gate.as_deref(),
            );
        }
        conduct_session
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn conduct_open(
    conduct_context: isize,
    conduct_notice: ConductNoticeSink,
    conduct_wake: ConductWakeSink,
) -> *mut ConductSession {
    let conduct_port: Arc<dyn AtelierNoticePort> = Arc::new(ConductEntrance {
        conduct_sink: Some((conduct_context, conduct_notice)),
    });
    let conduct_relay: AtelierWakeRelay = Arc::new(move |conduct_item| {
        unsafe {
            conduct_wake(
                conduct_context,
                Box::into_raw(Box::new(conduct_item)) as isize,
            )
        };
    });
    let conduct_session =
        ConductEntrance::default().conduct_open(Some(conduct_port), Some(conduct_relay));
    Box::into_raw(Box::new(conduct_session))
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn conduct_close(
    conduct_session: *mut ConductSession,
    _conduct_context: isize,
    _conduct_sink: ConductStringSink,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let conduct_answer = match AtelierEntrance.atelier_drain_prepare(
        &conduct_session.conduct_cell,
        &mut conduct_session.conduct_atelier,
        conduct_session.conduct_gate.as_deref(),
    ) {
        Ok(conduct_drain) => {
            AtelierEntrance.atelier_drain_run(&mut conduct_session.conduct_atelier, conduct_drain)
        }
        Err(conduct_answer) => conduct_answer,
    };
    match conduct_answer {
        AtelierCloseAnswer::AtelierCloseAcceptance => 1,
        AtelierCloseAnswer::AtelierCloseOccupancy => 3,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn conduct_release(conduct_session: *mut ConductSession) {
    drop(unsafe { Box::from_raw(conduct_session) });
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn conduct_wake_run(
    conduct_session: *mut ConductSession,
    conduct_wake: isize,
) {
    let conduct_session = unsafe { &mut *conduct_session };
    AtelierEntrance.atelier_wake_record(&mut conduct_session.conduct_deferral, *unsafe {
        Box::from_raw(conduct_wake as *mut AtelierWake)
    });
    let _ = AtelierEntrance.atelier_deferral_run(
        &mut conduct_session.conduct_atelier,
        &mut conduct_session.conduct_deferral,
        conduct_session.conduct_gate.as_deref(),
    );
}

unsafe fn conduct_notice_send(
    atelier_notice: &AtelierNotice,
    conduct_context: isize,
    conduct_notice: ConductNoticeSink,
) {
    let mut conduct_intake = [0u8; 24];
    let mut conduct_blueprint = [0u8; 17];
    let conduct_batch_bytes: Vec<u8>;
    let conduct_detector_bytes: Vec<u8>;
    let chandler_notice_bytes: Vec<u8>;
    let (conduct_kind, conduct_payload): (u8, &[u8]) = match atelier_notice {
        AtelierNotice::AtelierNoticeStartup => (1, &[]),
        AtelierNotice::AtelierNoticeTab(conduct_tab) => (
            3,
            conduct_tab
                .as_ref()
                .map_or(&[], |conduct_id| conduct_id.as_slice()),
        ),
        AtelierNotice::AtelierNoticeBatch(conduct_tab, conduct_batch, conduct_key) => {
            conduct_batch_bytes = {
                let mut conduct_bytes = Vec::with_capacity(32 + conduct_key.len());
                conduct_bytes.extend_from_slice(conduct_tab);
                conduct_bytes.extend_from_slice(conduct_batch);
                conduct_bytes.extend_from_slice(conduct_key.as_bytes());
                conduct_bytes
            };
            (5, &conduct_batch_bytes)
        }
        AtelierNotice::AtelierNoticeIntake(conduct_tab, conduct_revision) => {
            let (conduct_head, conduct_tail) = conduct_intake.split_at_mut(16);
            conduct_head.copy_from_slice(conduct_tab);
            conduct_tail.copy_from_slice(&conduct_revision.to_le_bytes());
            (6, &conduct_intake)
        }
        AtelierNotice::FootageWakeNotice(conduct_tab, _) => (7, conduct_tab.as_slice()),
        AtelierNotice::RoundsmanWakeNotice(_) => (8, &[]),
        AtelierNotice::MilestoneWakeNotice(_) => (9, &[]),
        AtelierNotice::SalveWakeNotice(_) => (10, &[]),
        AtelierNotice::WatchmanWakeNotice(conduct_tab, conduct_event) => {
            conduct_detector_bytes = conduct_detector_build(conduct_tab, conduct_event);
            (11, &conduct_detector_bytes)
        }
        AtelierNotice::SeismographWakeNotice(_) => (12, &[]),
        AtelierNotice::BlueprintWakeNotice(roundsman_notice) => {
            let (conduct_head, conduct_tail) = conduct_blueprint.split_at_mut(16);
            conduct_head.copy_from_slice(&roundsman_notice.roundsman_notice_key);
            conduct_tail.copy_from_slice(&[roundsman_notice.roundsman_notice_stream as u8]);
            (13, &conduct_blueprint)
        }
        AtelierNotice::SortieWakeNotice => (14, &[]),
        AtelierNotice::ForemanWakeNotice => (15, &[]),
        AtelierNotice::AtelierNoticeAdvisory(atelier_detail) => (16, atelier_detail.as_bytes()),
        AtelierNotice::RegimenWakeNotice => (17, &[]),
        AtelierNotice::ChandlerWakeNotice(chandler_notice) => {
            chandler_notice_bytes = chandler_notice_build(chandler_notice);
            (18, &chandler_notice_bytes)
        }
    };
    unsafe {
        conduct_notice(
            conduct_context,
            conduct_kind,
            conduct_payload.as_ptr(),
            conduct_payload.len(),
        );
    }
}

pub(crate) unsafe fn conduct_slice_read<'input, Item>(
    conduct_pointer: *const Item,
    conduct_length: usize,
) -> &'input [Item] {
    if conduct_length == 0 {
        &[]
    } else {
        unsafe { core::slice::from_raw_parts(conduct_pointer, conduct_length) }
    }
}

pub(crate) unsafe fn conduct_paths_read(
    mut conduct_units: *const u16,
    conduct_lengths: *const usize,
    conduct_count: usize,
) -> Vec<String> {
    let mut conduct_paths = Vec::with_capacity(conduct_count);
    for &conduct_length in unsafe { conduct_slice_read(conduct_lengths, conduct_count) } {
        conduct_paths.push(unsafe { conduct_wide_read(conduct_units, conduct_length) });
        conduct_units = conduct_units.wrapping_add(conduct_length);
    }
    conduct_paths
}

pub(crate) unsafe fn conduct_wide_read(conduct_unit: *const u16, conduct_length: usize) -> String {
    String::from_utf16_lossy(unsafe { conduct_slice_read(conduct_unit, conduct_length) })
}

pub(crate) unsafe fn conduct_string_send(
    conduct_context: isize,
    conduct_sink: ConductStringSink,
    conduct_string: &str,
) {
    let conduct_item = conduct_string_build(conduct_string);
    unsafe {
        conduct_sink(
            conduct_context,
            conduct_item.conduct_byte,
            conduct_item.conduct_length,
        )
    };
}

pub(crate) const fn conduct_number_build(conduct_low_word: u64, conduct_high_word: u64) -> u128 {
    (conduct_low_word as u128) | ((conduct_high_word as u128) << 64)
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct ConductStringItem {
    pub conduct_byte: *const u8,
    pub conduct_length: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ConductOptionItem<Value> {
    pub conduct_presence: u8,
    pub conduct_value: Value,
}

pub(crate) fn conduct_option_read<Value: Default>(
    conduct_option: Option<Value>,
) -> ConductOptionItem<Value> {
    ConductOptionItem {
        conduct_presence: conduct_option.is_some().into(),
        conduct_value: conduct_option.unwrap_or_default(),
    }
}

pub(crate) fn conduct_string_build(conduct_string: &str) -> ConductStringItem {
    ConductStringItem {
        conduct_byte: conduct_string.as_ptr(),
        conduct_length: conduct_string.len(),
    }
}

pub(crate) fn conduct_array_read(conduct_list: &[String]) -> Vec<ConductStringItem> {
    conduct_list
        .iter()
        .map(|conduct_string| conduct_string_build(conduct_string))
        .collect()
}

pub(crate) const fn conduct_number_split(conduct_value: u128) -> (u64, u64) {
    (conduct_value as u64, (conduct_value >> 64) as u64)
}
