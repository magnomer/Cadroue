pub mod contract;

use cadroue_workbench::atelier::AtelierEntrance;
use cadroue_workbench::atelier::contract::{AtelierContract as _, AtelierNotice};
use cadroue_workbench::foreman::ForemanEntrance;
use cadroue_workbench::foreman::contract::ForemanContract as _;
use cadroue_workbench::quire::QuireEntrance as WorkbenchEntrance;
use cadroue_workbench::quire::contract::{QuireContract as _, QuireKind, QuireRefusal};

use crate::conduct::contract::ConductSession;
use crate::conduct::{conduct_option_read, conduct_wide_read};
use crate::quire::contract::QuireTitleSink;

const QUIRE_KIND_LIST: [QuireKind; 8] = [
    QuireKind::QuireKindDivision,
    QuireKind::QuireKindEdit,
    QuireKind::QuireKindFix,
    QuireKind::QuireKindAudio,
    QuireKind::QuireKindConversion,
    QuireKind::QuireKindMerger,
    QuireKind::QuireKindChannel,
    QuireKind::QuireKindBatch,
];

#[unsafe(no_mangle)]
pub unsafe extern "system" fn quire_titles_read(
    conduct_session: *const ConductSession,
    conduct_context: isize,
    quire_sink: QuireTitleSink,
) {
    let quire_titles = WorkbenchEntrance
        .quire_titles_read(&unsafe { &*conduct_session }.conduct_atelier.atelier_quire);
    let quire_items: alloc::vec::Vec<_> = quire_titles
        .iter()
        .map(|quire_title| {
            let quire_name = conduct_option_read(quire_title.quire_tab.quire_name.as_deref());
            let quire_ordinal = conduct_option_read(quire_title.quire_ordinal);
            contract::QuireTitleItem {
                quire_identity: quire_title.quire_tab.quire_identity,
                quire_kind: quire_title.quire_tab.quire_kind as u8,
                quire_name_presence: quire_name.conduct_presence,
                quire_name_byte: quire_name.conduct_value.as_ptr(),
                quire_name_length: quire_name.conduct_value.len(),
                quire_ordinal_presence: quire_ordinal.conduct_presence,
                quire_ordinal: quire_ordinal.conduct_value,
                quire_selection: u8::from(quire_title.quire_selection),
            }
        })
        .collect();
    unsafe { quire_sink(conduct_context, quire_items.as_ptr(), quire_items.len()) };
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn quire_entrance_select(
    conduct_session: *mut ConductSession,
    quire_identity: *const [u8; 16],
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let quire_result = WorkbenchEntrance
        .quire_select(&mut conduct_session.conduct_atelier.atelier_quire, unsafe {
            *quire_identity
        });
    if matches!(quire_result, Ok(true)) {
        quire_notice_send(conduct_session);
    }
    quire_flag_convert(quire_result)
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn quire_entrance_close(
    conduct_session: *mut ConductSession,
    quire_identity: *const [u8; 16],
    quire_confirmation: u8,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let quire_identity = unsafe { *quire_identity };
    if quire_confirmation == 0
        && ForemanEntrance.foreman_tab_check(
            &conduct_session.conduct_atelier.atelier_foreman,
            quire_identity,
        )
    {
        return match WorkbenchEntrance.quire_kind_read(
            &conduct_session.conduct_atelier.atelier_quire,
            quire_identity,
        ) {
            Some(_) => 2,
            None => 4,
        };
    }
    match AtelierEntrance.atelier_stall_remove(&mut conduct_session.conduct_atelier, quire_identity)
    {
        Ok(_) => {
            quire_notice_send(conduct_session);
            1
        }
        Err(quire_refusal) => quire_refusal_convert(quire_refusal),
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn quire_name_change(
    conduct_session: *mut ConductSession,
    quire_identity: *const [u8; 16],
    quire_unit: *const u16,
    quire_length: usize,
) -> u8 {
    let quire_input = unsafe { conduct_wide_read(quire_unit, quire_length) };
    let conduct_session = unsafe { &mut *conduct_session };
    let quire_result = WorkbenchEntrance.quire_name_change(
        &mut conduct_session.conduct_atelier.atelier_quire,
        unsafe { *quire_identity },
        Some(quire_input),
    );
    if matches!(quire_result, Ok(true)) {
        quire_notice_send(conduct_session);
    }
    quire_flag_convert(quire_result)
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn quire_entrance_move(
    conduct_session: *mut ConductSession,
    quire_identity: *const [u8; 16],
    quire_index: i32,
) -> u8 {
    quire_flag_convert(
        WorkbenchEntrance.quire_tab_move(
            &mut unsafe { &mut *conduct_session }
                .conduct_atelier
                .atelier_quire,
            unsafe { *quire_identity },
            quire_index as usize,
        ),
    )
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn quire_entrance_clear(conduct_session: *mut ConductSession) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let quire_result = AtelierEntrance.atelier_tab_clear(
        &mut conduct_session.conduct_atelier,
        conduct_session.conduct_gate.as_deref(),
    );
    quire_notice_send(conduct_session);
    u8::from(quire_result)
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn quire_entrance_add(
    conduct_session: *mut ConductSession,
    quire_kind: u8,
    quire_identity: *mut [u8; 16],
) -> u8 {
    let Some(&quire_kind) = QUIRE_KIND_LIST.get(usize::from(quire_kind)) else {
        return 6;
    };
    let conduct_session = unsafe { &mut *conduct_session };
    match AtelierEntrance.atelier_tab_add(&mut conduct_session.conduct_atelier, quire_kind) {
        Ok(quire_result) => {
            unsafe { *quire_identity = quire_result };
            quire_notice_send(conduct_session);
            1
        }
        Err(quire_refusal) => quire_refusal_convert(quire_refusal),
    }
}

fn quire_notice_send(conduct_session: &ConductSession) {
    if let Some(quire_gate) = conduct_session.conduct_gate.as_deref() {
        let quire_selection =
            WorkbenchEntrance.quire_selection_read(&conduct_session.conduct_atelier.atelier_quire);
        let _ = AtelierEntrance
            .atelier_gate_send(quire_gate, AtelierNotice::AtelierNoticeTab(quire_selection));
    }
}

const fn quire_refusal_convert(quire_refusal: QuireRefusal) -> u8 {
    match quire_refusal {
        QuireRefusal::QuireRefusalAbsence => 4,
        QuireRefusal::QuireRefusalUnavailability => 5,
    }
}

const fn quire_flag_convert(quire_result: Result<bool, QuireRefusal>) -> u8 {
    match quire_result {
        Ok(true) => 1,
        Ok(false) => 3,
        Err(quire_refusal) => quire_refusal_convert(quire_refusal),
    }
}
