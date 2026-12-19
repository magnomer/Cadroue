use alloc::vec::Vec;

use cadroue_workbench::atelier::contract::WatchmanWakeEvent;
use cadroue_workbench::chandler::contract::{ChandlerMode, ChandlerNotice, ChandlerRefusal};

pub(super) fn conduct_detector_build(
    conduct_tab: &[u8; 16],
    conduct_event: &WatchmanWakeEvent,
) -> Vec<u8> {
    let (conduct_code, conduct_opening, conduct_exit, conduct_detail) = match conduct_event {
        WatchmanWakeEvent::WatchmanWakeFraction(conduct_opening) => (1, conduct_opening, None, ""),
        WatchmanWakeEvent::WatchmanWakeCancellation(conduct_opening) => {
            (2, conduct_opening, None, "")
        }
        WatchmanWakeEvent::WatchmanWakeCeiling(conduct_opening) => (3, conduct_opening, None, ""),
        WatchmanWakeEvent::WatchmanWakeFailure(conduct_opening, conduct_exit, conduct_reason) => (
            4,
            conduct_opening,
            conduct_exit.as_ref(),
            conduct_reason.as_str(),
        ),
        WatchmanWakeEvent::WatchmanWakeCompletion(conduct_opening, _) => {
            (5, conduct_opening, None, "")
        }
    };
    let mut conduct_bytes = Vec::with_capacity(26 + conduct_detail.len());
    conduct_bytes.extend_from_slice(conduct_tab);
    conduct_bytes.extend_from_slice(&conduct_opening.to_le_bytes());
    conduct_bytes.push(conduct_code);
    if let Some(conduct_exit) = conduct_exit {
        conduct_bytes.push(1);
        conduct_bytes.extend_from_slice(&conduct_exit.watchman_exit_code.to_le_bytes());
        conduct_bytes.push(u8::from(conduct_exit.watchman_exit_visibility));
        conduct_bytes
            .extend_from_slice(&(conduct_exit.watchman_exit_key.len() as u32).to_le_bytes());
        conduct_bytes.extend_from_slice(conduct_exit.watchman_exit_key.as_bytes());
        if let Some(conduct_symbol) = &conduct_exit.watchman_exit_symbol {
            conduct_bytes.push(1);
            conduct_bytes.extend_from_slice(&(conduct_symbol.len() as u32).to_le_bytes());
            conduct_bytes.extend_from_slice(conduct_symbol.as_bytes());
        } else {
            conduct_bytes.push(0);
        }
    } else {
        conduct_bytes.push(0);
    }
    conduct_bytes.extend_from_slice(conduct_detail.as_bytes());
    conduct_bytes
}

pub(super) fn chandler_notice_build(chandler_notice: &ChandlerNotice) -> Vec<u8> {
    let chandler_mode = match chandler_notice {
        ChandlerNotice::ChandlerNoticeRatio { chandler_mode, .. }
        | ChandlerNotice::ChandlerNoticeCompletion { chandler_mode, .. }
        | ChandlerNotice::ChandlerNoticeFailure { chandler_mode, .. }
        | ChandlerNotice::ChandlerNoticeCancellation { chandler_mode } => match chandler_mode {
            ChandlerMode::ChandlerFlyleafMode => 0u8,
            ChandlerMode::ChandlerSystemMode => 1u8,
        },
    };
    let mut conduct_bytes = Vec::new();
    conduct_bytes.push(chandler_mode);
    match chandler_notice {
        ChandlerNotice::ChandlerNoticeRatio { chandler_ratio, .. } => {
            conduct_bytes.push(1);
            conduct_bytes.extend_from_slice(&chandler_ratio.to_le_bytes());
        }
        ChandlerNotice::ChandlerNoticeCompletion {
            chandler_installed_flag,
            chandler_library_folder,
            ..
        } => {
            conduct_bytes.push(2);
            conduct_bytes.push(u8::from(*chandler_installed_flag));
            if let Some(chandler_library) = chandler_library_folder {
                conduct_bytes.push(1);
                conduct_bytes.extend_from_slice(&(chandler_library.len() as u32).to_le_bytes());
                conduct_bytes.extend_from_slice(chandler_library.as_bytes());
            } else {
                conduct_bytes.push(0);
            }
        }
        ChandlerNotice::ChandlerNoticeFailure {
            chandler_refusal, ..
        } => {
            conduct_bytes.push(3);
            let chandler_detail = match chandler_refusal {
                ChandlerRefusal::ChandlerReasonDependency(chandler_detail)
                | ChandlerRefusal::ChandlerReasonTransfer(chandler_detail)
                | ChandlerRefusal::ChandlerReasonAsset(chandler_detail)
                | ChandlerRefusal::ChandlerReasonShader(chandler_detail)
                | ChandlerRefusal::ChandlerReasonLibrary(chandler_detail)
                | ChandlerRefusal::ChandlerReasonOccupancy(chandler_detail) => {
                    chandler_detail.as_str()
                }
                ChandlerRefusal::ChandlerReasonCancellation => "",
            };
            conduct_bytes.extend_from_slice(chandler_detail.as_bytes());
        }
        ChandlerNotice::ChandlerNoticeCancellation { .. } => {
            conduct_bytes.push(4);
        }
    }
    conduct_bytes
}
