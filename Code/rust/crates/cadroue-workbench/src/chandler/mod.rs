pub mod contract;

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicUsize, Ordering};

use cadroue_application::chandler::contract::{
    ChandlerContract as ChandlerUnit, ChandlerMode as ChandlerUnitMode,
    ChandlerRefusal as ChandlerUnitRefusal,
};
use cadroue_application::marshal::contract::{MarshalAnswer, MarshalToken};

use crate::chandler::contract::{
    ChandlerContract, ChandlerMode, ChandlerNotice, ChandlerRefusal, ChandlerReport,
    ChandlerStatus, ChandlerWake,
};

const CHANDLER_DRAIN_TIMEOUT: u64 = 5_000;
const CHANDLER_RATIO_STEPS: f64 = 100.0;

#[derive(Default)]
struct ChandlerSlot {
    chandler_running_flag: bool,
    chandler_ratio: f64,
    chandler_serial: u64,
    chandler_token: Option<MarshalToken>,
}

pub struct ChandlerSession {
    chandler_unit: cadroue_application::chandler::ChandlerEntrance,
    chandler_wake: Option<ChandlerWake>,
    chandler_serial: u64,
    chandler_flyleaf_state: ChandlerSlot,
    chandler_system_state: ChandlerSlot,
    chandler_retired_tokens: Vec<MarshalToken>,
}

#[must_use]
pub struct ChandlerDrain {
    chandler_drain_unit: cadroue_application::chandler::ChandlerEntrance,
    chandler_drain_tokens: Vec<MarshalToken>,
}

pub struct ChandlerEntrance;

impl ChandlerContract for ChandlerEntrance {
    fn chandler_create(
        &self,
        chandler_unit: cadroue_application::chandler::ChandlerEntrance,
        chandler_wake: Option<ChandlerWake>,
    ) -> ChandlerSession {
        ChandlerSession {
            chandler_unit,
            chandler_wake,
            chandler_serial: 0,
            chandler_flyleaf_state: ChandlerSlot::default(),
            chandler_system_state: ChandlerSlot::default(),
            chandler_retired_tokens: Vec::new(),
        }
    }

    fn chandler_status_read(
        &self,
        chandler_session: &ChandlerSession,
        chandler_mode: ChandlerMode,
    ) -> Result<ChandlerStatus, ChandlerRefusal> {
        let chandler_status = ChandlerUnit::chandler_status_read(
            &chandler_session.chandler_unit,
            chandler_mode_convert(chandler_mode),
        )
        .map_err(chandler_refusal_convert)?;
        let chandler_slot = chandler_slot_read(chandler_session, chandler_mode);
        Ok(ChandlerStatus {
            chandler_installed_flag: chandler_status.chandler_installed_flag,
            chandler_running_flag: chandler_slot.chandler_running_flag,
            chandler_ratio: chandler_slot.chandler_ratio,
            chandler_root_folder: chandler_status.chandler_root_folder,
            chandler_library_folder: chandler_status.chandler_library_folder,
        })
    }

    fn chandler_folder_prepare(
        &self,
        chandler_session: &ChandlerSession,
        chandler_mode: ChandlerMode,
    ) -> Result<String, ChandlerRefusal> {
        ChandlerUnit::chandler_folder_prepare(
            &chandler_session.chandler_unit,
            chandler_mode_convert(chandler_mode),
        )
        .map_err(chandler_refusal_convert)
    }

    fn chandler_install_start(
        &self,
        chandler_session: &mut ChandlerSession,
        chandler_mode: ChandlerMode,
    ) -> Result<(), ChandlerRefusal> {
        if chandler_slot_read(chandler_session, chandler_mode).chandler_running_flag {
            return Err(ChandlerRefusal::ChandlerReasonOccupancy(String::from(
                "Installation is already running.",
            )));
        }
        chandler_session.chandler_serial = chandler_session.chandler_serial.wrapping_add(1);
        let chandler_serial = chandler_session.chandler_serial;
        let chandler_ratio_wake = chandler_session.chandler_wake.clone();
        let chandler_bucket = Arc::new(AtomicUsize::new(usize::MAX));
        let chandler_progress = Arc::new(move |chandler_value: f64| {
            let chandler_ratio = chandler_value.clamp(0.0, 1.0);
            let chandler_index = (chandler_ratio * CHANDLER_RATIO_STEPS) as usize;
            if chandler_bucket.swap(chandler_index, Ordering::AcqRel) != chandler_index
                && let Some(chandler_wake) = &chandler_ratio_wake
            {
                chandler_wake(
                    chandler_mode,
                    chandler_serial,
                    ChandlerReport::ChandlerRatioNotice { chandler_ratio },
                );
            }
        });
        let chandler_completion_wake = chandler_session.chandler_wake.clone();
        let chandler_wake = chandler_completion_wake.map(|chandler_wake| {
            Arc::new(
                move |_chandler_token,
                      chandler_answer: MarshalAnswer<
                    cadroue_application::chandler::contract::ChandlerReply,
                >| {
                    let chandler_reply = match chandler_answer {
                        MarshalAnswer::MarshalAnswerValue(Ok(chandler_status)) => Ok((
                            chandler_status.chandler_installed_flag,
                            chandler_status.chandler_root_folder,
                            chandler_status.chandler_library_folder,
                        )),
                        MarshalAnswer::MarshalAnswerValue(Err(chandler_refusal)) => {
                            Err(chandler_refusal_convert(chandler_refusal))
                        }
                        MarshalAnswer::MarshalAnswerCancellation => {
                            Err(ChandlerRefusal::ChandlerReasonCancellation)
                        }
                        MarshalAnswer::MarshalAnswerPanic => {
                            Err(ChandlerRefusal::ChandlerReasonDependency(String::from(
                                "Installer task panicked.",
                            )))
                        }
                    };
                    chandler_wake(
                        chandler_mode,
                        chandler_serial,
                        ChandlerReport::ChandlerCompletionNotice { chandler_reply },
                    );
                },
            )
                as cadroue_application::marshal::contract::MarshalWake<
                    cadroue_application::chandler::contract::ChandlerReply,
                >
        });
        let chandler_token = ChandlerUnit::chandler_install_run(
            &chandler_session.chandler_unit,
            chandler_mode_convert(chandler_mode),
            chandler_progress,
            chandler_wake,
        )
        .map_err(ChandlerRefusal::ChandlerReasonDependency)?;
        let chandler_slot = chandler_slot_seek(chandler_session, chandler_mode);
        chandler_slot.chandler_running_flag = true;
        chandler_slot.chandler_ratio = 0.0;
        chandler_slot.chandler_serial = chandler_serial;
        chandler_slot.chandler_token = Some(chandler_token);
        Ok(())
    }

    fn chandler_install_cancel(
        &self,
        chandler_session: &mut ChandlerSession,
        chandler_mode: ChandlerMode,
    ) -> bool {
        let chandler_slot = chandler_slot_seek(chandler_session, chandler_mode);
        if !chandler_slot.chandler_running_flag {
            return false;
        }
        chandler_slot.chandler_running_flag = false;
        chandler_slot.chandler_ratio = 0.0;
        if let Some(chandler_token) = chandler_slot.chandler_token.take() {
            let _ = ChandlerUnit::chandler_install_cancel(
                &chandler_session.chandler_unit,
                chandler_token,
            );
            chandler_session
                .chandler_retired_tokens
                .push(chandler_token);
        }
        true
    }

    fn chandler_finish(
        &self,
        chandler_session: &mut ChandlerSession,
        chandler_mode: ChandlerMode,
        chandler_serial: u64,
        chandler_report: ChandlerReport,
    ) -> Option<ChandlerNotice> {
        let chandler_slot = chandler_slot_seek(chandler_session, chandler_mode);
        if !chandler_slot.chandler_running_flag || chandler_slot.chandler_serial != chandler_serial
        {
            return None;
        }
        match chandler_report {
            ChandlerReport::ChandlerRatioNotice { chandler_ratio } => {
                chandler_slot.chandler_ratio = chandler_ratio;
                Some(ChandlerNotice::ChandlerNoticeRatio {
                    chandler_mode,
                    chandler_ratio: chandler_ratio.to_bits(),
                })
            }
            ChandlerReport::ChandlerCompletionNotice { chandler_reply } => {
                chandler_slot.chandler_running_flag = false;
                chandler_slot.chandler_token = None;
                match chandler_reply {
                    Ok((
                        chandler_installed_flag,
                        chandler_root_folder,
                        chandler_library_folder,
                    )) => {
                        chandler_slot.chandler_ratio = 1.0;
                        Some(ChandlerNotice::ChandlerNoticeCompletion {
                            chandler_mode,
                            chandler_installed_flag,
                            chandler_root_folder,
                            chandler_library_folder,
                        })
                    }
                    Err(ChandlerRefusal::ChandlerReasonCancellation) => {
                        chandler_slot.chandler_ratio = 0.0;
                        Some(ChandlerNotice::ChandlerNoticeCancellation { chandler_mode })
                    }
                    Err(chandler_refusal) => {
                        chandler_slot.chandler_ratio = 0.0;
                        Some(ChandlerNotice::ChandlerNoticeFailure {
                            chandler_mode,
                            chandler_refusal,
                        })
                    }
                }
            }
        }
    }

    fn chandler_close(&self, chandler_session: &mut ChandlerSession) -> ChandlerDrain {
        let mut chandler_drain_tokens =
            core::mem::take(&mut chandler_session.chandler_retired_tokens);
        for chandler_slot in [
            &mut chandler_session.chandler_flyleaf_state,
            &mut chandler_session.chandler_system_state,
        ] {
            chandler_slot.chandler_running_flag = false;
            chandler_slot.chandler_ratio = 0.0;
            if let Some(chandler_token) = chandler_slot.chandler_token.take() {
                let _ = ChandlerUnit::chandler_install_cancel(
                    &chandler_session.chandler_unit,
                    chandler_token,
                );
                chandler_drain_tokens.push(chandler_token);
            }
        }
        ChandlerDrain {
            chandler_drain_unit: chandler_session.chandler_unit.clone(),
            chandler_drain_tokens,
        }
    }

    fn chandler_drain_run(&self, chandler_drain: ChandlerDrain) {
        if !chandler_drain.chandler_drain_tokens.is_empty() {
            let _ = ChandlerUnit::chandler_drain_run(
                &chandler_drain.chandler_drain_unit,
                &chandler_drain.chandler_drain_tokens,
                CHANDLER_DRAIN_TIMEOUT,
            );
        }
    }

    fn chandler_running_check(&self, chandler_session: &ChandlerSession) -> bool {
        chandler_session
            .chandler_flyleaf_state
            .chandler_running_flag
            || chandler_session.chandler_system_state.chandler_running_flag
    }
}

fn chandler_slot_read(
    chandler_session: &ChandlerSession,
    chandler_mode: ChandlerMode,
) -> &ChandlerSlot {
    match chandler_mode {
        ChandlerMode::ChandlerFlyleafMode => &chandler_session.chandler_flyleaf_state,
        ChandlerMode::ChandlerSystemMode => &chandler_session.chandler_system_state,
    }
}

fn chandler_slot_seek(
    chandler_session: &mut ChandlerSession,
    chandler_mode: ChandlerMode,
) -> &mut ChandlerSlot {
    match chandler_mode {
        ChandlerMode::ChandlerFlyleafMode => &mut chandler_session.chandler_flyleaf_state,
        ChandlerMode::ChandlerSystemMode => &mut chandler_session.chandler_system_state,
    }
}

fn chandler_mode_convert(chandler_mode: ChandlerMode) -> ChandlerUnitMode {
    match chandler_mode {
        ChandlerMode::ChandlerFlyleafMode => ChandlerUnitMode::ChandlerFlyleafMode,
        ChandlerMode::ChandlerSystemMode => ChandlerUnitMode::ChandlerSystemMode,
    }
}

fn chandler_refusal_convert(chandler_refusal: ChandlerUnitRefusal) -> ChandlerRefusal {
    match chandler_refusal {
        ChandlerUnitRefusal::ChandlerReasonDependency(chandler_detail) => {
            ChandlerRefusal::ChandlerReasonDependency(chandler_detail)
        }
        ChandlerUnitRefusal::ChandlerReasonTransfer(chandler_detail) => {
            ChandlerRefusal::ChandlerReasonTransfer(chandler_detail)
        }
        ChandlerUnitRefusal::ChandlerReasonAsset(chandler_detail) => {
            ChandlerRefusal::ChandlerReasonAsset(chandler_detail)
        }
        ChandlerUnitRefusal::ChandlerReasonShader(chandler_detail) => {
            ChandlerRefusal::ChandlerReasonShader(chandler_detail)
        }
        ChandlerUnitRefusal::ChandlerReasonLibrary(chandler_detail) => {
            ChandlerRefusal::ChandlerReasonLibrary(chandler_detail)
        }
        ChandlerUnitRefusal::ChandlerReasonOccupancy(chandler_detail) => {
            ChandlerRefusal::ChandlerReasonOccupancy(chandler_detail)
        }
        ChandlerUnitRefusal::ChandlerReasonCancellation => {
            ChandlerRefusal::ChandlerReasonCancellation
        }
    }
}
