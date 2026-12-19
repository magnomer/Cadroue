pub mod contract;
mod convert;

use cadroue_workbench::atelier::{AtelierEntrance as Atelier, contract::AtelierContract as _};
use cadroue_workbench::blueprint::{
    BlueprintEntrance as Workbench,
    contract::{
        BlueprintCaseInput, BlueprintContract as _, BlueprintDraftEdit, BlueprintOutputEdit,
        BlueprintReason::{
            self, BlueprintReasonKey, BlueprintReasonStaleness, BlueprintReasonUnavailability,
        },
        BlueprintSession,
        BlueprintVerdict::{VerdictAcceptance, VerdictRejection},
    },
};
use cadroue_workbench::formulary::contract::FormularySession;
use cadroue_workbench::roundsman::{
    RoundsmanEntrance as Roundsman,
    contract::{
        RoundsmanCaseDenial::{self, RoundsmanCaseAbsence, RoundsmanCaseWorker},
        RoundsmanCaseStream, RoundsmanContract as _, RoundsmanSession,
    },
};

use crate::blueprint::contract::{BlueprintReadingSink, BlueprintTrialSink};
use crate::conduct::{conduct_wide_read, contract::ConductSession};

type BlueprintHandles<'input> = (
    &'input mut BlueprintSession,
    &'input mut FormularySession,
    &'input mut RoundsmanSession,
);

#[unsafe(no_mangle)]
pub unsafe extern "system" fn blueprint_draft_open(
    conduct_session: *mut ConductSession,
    blueprint_tab: *const [u8; 16],
    blueprint_output: *mut [u8; 16],
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let blueprint_hold = &mut conduct_session.conduct_atelier.atelier_rack.formulary_hold;
    let (blueprint_rack, blueprint_workbench) = Atelier.atelier_hold_seek(blueprint_hold);
    let blueprint_result = blueprint_workbench
        .ok_or(BlueprintReasonUnavailability)
        .and_then(|blueprint_board| {
            Workbench
                .blueprint_draft_open(blueprint_board, blueprint_rack, unsafe { *blueprint_tab })
        });
    convert::blueprint_open_write(blueprint_result, unsafe { &mut *blueprint_output })
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn blueprint_draft_read(
    conduct_session: *const ConductSession,
    blueprint_key: *const [u8; 16],
    conduct_context: isize,
    blueprint_sink: BlueprintReadingSink,
) -> u8 {
    let conduct_session = unsafe { &*conduct_session };
    let (blueprint_rack, blueprint_workbench) =
        Atelier.atelier_hold_read(&conduct_session.conduct_atelier.atelier_rack.formulary_hold);
    let Some(blueprint_board) = blueprint_workbench else {
        return convert::blueprint_reason_convert(BlueprintReasonUnavailability);
    };
    match Workbench.blueprint_draft_read(blueprint_board, blueprint_rack, unsafe { *blueprint_key })
    {
        VerdictAcceptance(blueprint_reading) => {
            let blueprint_option = convert::blueprint_option_build(&blueprint_reading);
            let blueprint_snapshot =
                convert::blueprint_reading_build(&blueprint_reading, &blueprint_option);
            unsafe { blueprint_sink(conduct_context, &blueprint_snapshot) };
            1
        }
        VerdictRejection(blueprint_reason) => convert::blueprint_reason_convert(blueprint_reason),
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn blueprint_trial_read(
    conduct_session: *const ConductSession,
    blueprint_key: *const [u8; 16],
    blueprint_stream: u8,
    conduct_context: isize,
    blueprint_sink: BlueprintTrialSink,
) -> u8 {
    let blueprint_atelier = &unsafe { &*conduct_session }.conduct_atelier;
    let Some(blueprint_guard) = blueprint_atelier.atelier_roundsman.as_ref() else {
        return convert::blueprint_denial_convert(Err(RoundsmanCaseWorker));
    };
    let (_, blueprint_board) =
        Atelier.atelier_hold_read(&blueprint_atelier.atelier_rack.formulary_hold);
    let Some(blueprint_board) = blueprint_board else {
        return convert::blueprint_denial_convert(Err(RoundsmanCaseAbsence));
    };
    let Some(blueprint_stream) = convert::blueprint_stream_convert(blueprint_stream) else {
        return convert::blueprint_reason_convert(BlueprintReasonKey);
    };
    match Workbench.blueprint_case_read(
        blueprint_board,
        blueprint_guard,
        unsafe { *blueprint_key },
        blueprint_stream,
    ) {
        Ok(blueprint_reading) => {
            let blueprint_rows =
                convert::blueprint_rows_build(&blueprint_reading.roundsman_case_rows);
            let blueprint_snapshot =
                convert::blueprint_trial_build(&blueprint_reading, &blueprint_rows);
            unsafe { blueprint_sink(conduct_context, &blueprint_snapshot) };
            1
        }
        Err(blueprint_denial) => convert::blueprint_denial_convert(Err(blueprint_denial)),
    }
}

#[allow(clippy::too_many_arguments)]
#[unsafe(no_mangle)]
pub unsafe extern "system" fn blueprint_draft_commit(
    conduct_session: *mut ConductSession,
    blueprint_key: *const [u8; 16],
    blueprint_revision: u64,
    blueprint_action: u8,
    blueprint_field: u8,
    blueprint_caret: u32,
    blueprint_count: u32,
    blueprint_presence: u8,
    blueprint_value: *const u16,
    blueprint_length: usize,
    blueprint_flag: u8,
) -> u8 {
    let conduct_session = unsafe { &mut *conduct_session };
    let blueprint_key = unsafe { *blueprint_key };
    let blueprint_presence = blueprint_presence != 0;
    let blueprint_flag = blueprint_flag != 0;
    match blueprint_action {
        0 => {
            let blueprint_value = unsafe { conduct_wide_read(blueprint_value, blueprint_length) };
            match convert::blueprint_edit_build(
                blueprint_field,
                blueprint_presence,
                &blueprint_value,
                blueprint_flag,
            ) {
                Ok(blueprint_edit) => blueprint_edit_run(
                    conduct_session,
                    blueprint_key,
                    blueprint_revision,
                    &blueprint_edit,
                ),
                Err(blueprint_reason) => convert::blueprint_reason_convert(blueprint_reason),
            }
        }
        1 => {
            let blueprint_value = unsafe { conduct_wide_read(blueprint_value, blueprint_length) };
            let blueprint_edit =
                BlueprintDraftEdit::BlueprintEditOutput(BlueprintOutputEdit::BlueprintEditToken(
                    blueprint_caret,
                    &blueprint_value,
                    blueprint_presence.then_some(blueprint_count),
                ));
            blueprint_edit_run(
                conduct_session,
                blueprint_key,
                blueprint_revision,
                &blueprint_edit,
            )
        }
        2 => {
            let blueprint_value = unsafe { conduct_wide_read(blueprint_value, blueprint_length) };
            match convert::blueprint_stream_convert(blueprint_field) {
                Some(blueprint_stream) => convert::blueprint_denial_convert(blueprint_trial_start(
                    conduct_session,
                    blueprint_key,
                    blueprint_stream,
                    blueprint_presence.then_some(blueprint_value.as_str()),
                )),
                None => convert::blueprint_reason_convert(BlueprintReasonKey),
            }
        }
        3 => blueprint_apply_run(conduct_session, blueprint_key, blueprint_revision)
            .map_or_else(convert::blueprint_reason_convert, |()| 1),
        4 => blueprint_close_run(conduct_session, blueprint_key),
        5 => convert::blueprint_denial_convert(blueprint_trial_cancel(
            conduct_session,
            blueprint_key,
        )),
        _ => convert::blueprint_reason_convert(BlueprintReasonUnavailability),
    }
}

fn blueprint_edit_run(
    conduct_session: &mut ConductSession,
    blueprint_key: [u8; 16],
    blueprint_revision: u64,
    blueprint_edit: &BlueprintDraftEdit<'_>,
) -> u8 {
    let blueprint_pack = match blueprint_handles_seek(conduct_session) {
        Ok(blueprint_pack) => blueprint_pack,
        Err(blueprint_reason) => return convert::blueprint_reason_convert(blueprint_reason),
    };
    if let Err(blueprint_reason) =
        blueprint_check(&blueprint_pack, blueprint_key, blueprint_revision)
    {
        return convert::blueprint_reason_convert(blueprint_reason);
    }
    let blueprint_verdict = Workbench.blueprint_draft_update(
        blueprint_pack.0,
        blueprint_pack.1,
        blueprint_pack.2,
        blueprint_key,
        blueprint_edit,
    );
    convert::blueprint_code_convert(&blueprint_verdict)
}

fn blueprint_apply_run(
    conduct_session: &mut ConductSession,
    blueprint_key: [u8; 16],
    blueprint_revision: u64,
) -> Result<(), BlueprintReason> {
    let blueprint_pack = blueprint_handles_seek(conduct_session)?;
    blueprint_check(&blueprint_pack, blueprint_key, blueprint_revision)?;
    Workbench.blueprint_draft_apply(
        blueprint_pack.0,
        blueprint_pack.1,
        blueprint_pack.2,
        blueprint_key,
    )
}

fn blueprint_close_run(conduct_session: &mut ConductSession, blueprint_key: [u8; 16]) -> u8 {
    let Ok(blueprint_pack) = blueprint_handles_seek(conduct_session) else {
        return convert::blueprint_reason_convert(BlueprintReasonUnavailability);
    };
    let (blueprint_verdict, blueprint_drain) =
        Workbench.blueprint_draft_close(blueprint_pack.0, blueprint_pack.2, blueprint_key);
    if let Some(blueprint_drain) = blueprint_drain {
        let blueprint_hold = &mut conduct_session.conduct_atelier.atelier_rack.formulary_hold;
        Atelier.atelier_hold_record(blueprint_hold, blueprint_drain);
    }
    convert::blueprint_code_convert(&blueprint_verdict)
}

fn blueprint_trial_start(
    conduct_session: &mut ConductSession,
    blueprint_key: [u8; 16],
    blueprint_stream: RoundsmanCaseStream,
    blueprint_folder: Option<&str>,
) -> Result<(), RoundsmanCaseDenial> {
    let blueprint_pack = blueprint_trial_seek(conduct_session)?;
    Workbench.blueprint_case_start(
        blueprint_pack.2,
        blueprint_pack.1,
        blueprint_pack.0,
        BlueprintCaseInput {
            blueprint_case_key: blueprint_key,
            blueprint_case_stream: blueprint_stream,
            blueprint_case_folder: blueprint_folder,
        },
    )
}

fn blueprint_trial_cancel(
    conduct_session: &mut ConductSession,
    blueprint_key: [u8; 16],
) -> Result<(), RoundsmanCaseDenial> {
    Roundsman.roundsman_case_cancel(blueprint_trial_seek(conduct_session)?.0, blueprint_key);
    Ok(())
}

fn blueprint_trial_seek(
    conduct_session: &mut ConductSession,
) -> Result<(&mut RoundsmanSession, &FormularySession, &BlueprintSession), RoundsmanCaseDenial> {
    let blueprint_atelier = &mut conduct_session.conduct_atelier;
    let blueprint_guard = blueprint_atelier
        .atelier_roundsman
        .as_mut()
        .ok_or(RoundsmanCaseWorker)?;
    let (blueprint_rack, blueprint_board) =
        Atelier.atelier_hold_read(&blueprint_atelier.atelier_rack.formulary_hold);
    let blueprint_board = blueprint_board.ok_or(RoundsmanCaseAbsence)?;
    Ok((blueprint_guard, blueprint_rack, blueprint_board))
}

fn blueprint_handles_seek(
    conduct_session: &mut ConductSession,
) -> Result<BlueprintHandles<'_>, BlueprintReason> {
    let blueprint_atelier = &mut conduct_session.conduct_atelier;
    let blueprint_guard = blueprint_atelier
        .atelier_roundsman
        .as_mut()
        .ok_or(BlueprintReasonUnavailability)?;
    let (blueprint_rack, blueprint_board) =
        Atelier.atelier_hold_seek(&mut blueprint_atelier.atelier_rack.formulary_hold);
    let blueprint_board = blueprint_board.ok_or(BlueprintReasonUnavailability)?;
    Ok((blueprint_board, blueprint_rack, blueprint_guard))
}

fn blueprint_check(
    blueprint_pack: &BlueprintHandles<'_>,
    blueprint_key: [u8; 16],
    blueprint_revision: u64,
) -> Result<(), BlueprintReason> {
    if Workbench.blueprint_revision_read(blueprint_pack.0, blueprint_pack.1, blueprint_key)?
        != blueprint_revision
    {
        return Err(BlueprintReasonStaleness);
    }
    Ok(())
}
