pub mod contract;

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

use cadroue_domain::chandler::contract::{
    ChandlerMode as DomainMode, ChandlerRefusal as DomainRefusal, ChandlerStatus as DomainStatus,
};
use cadroue_domain::supply::DomainSupply;

use crate::chandler::contract::{
    ChandlerContract, ChandlerMode, ChandlerProgress, ChandlerRefusal, ChandlerReply,
    ChandlerStatus,
};
use crate::marshal::MarshalEntrance;
use crate::marshal::contract::{MarshalContract as _, MarshalStatus, MarshalToken, MarshalWake};

#[derive(Clone)]
pub struct ChandlerEntrance {
    chandler_entrance_supply: Arc<DomainSupply>,
    marshal_entrance: MarshalEntrance,
}

impl ChandlerEntrance {
    pub(crate) fn chandler_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        let marshal_entrance = MarshalEntrance::marshal_entrance_create(Arc::clone(&domain_supply));
        Self {
            chandler_entrance_supply: domain_supply,
            marshal_entrance,
        }
    }
}

impl ChandlerContract for ChandlerEntrance {
    fn chandler_status_read(
        &self,
        chandler_mode: ChandlerMode,
    ) -> Result<ChandlerStatus, ChandlerRefusal> {
        self.chandler_entrance_supply
            .chandler_store_port
            .chandler_status_read(chandler_mode_convert(chandler_mode))
            .map(chandler_status_convert)
            .map_err(chandler_refusal_convert)
    }

    fn chandler_folder_prepare(
        &self,
        chandler_mode: ChandlerMode,
    ) -> Result<String, ChandlerRefusal> {
        self.chandler_entrance_supply
            .chandler_store_port
            .chandler_folder_prepare(chandler_mode_convert(chandler_mode))
            .map_err(chandler_refusal_convert)
    }

    fn chandler_install_run(
        &self,
        chandler_mode: ChandlerMode,
        chandler_progress: ChandlerProgress,
        chandler_wake: Option<MarshalWake<ChandlerReply>>,
    ) -> Result<MarshalToken, String> {
        let chandler_supply = Arc::clone(&self.chandler_entrance_supply);
        let chandler_cancellation = Arc::new(AtomicBool::new(false));
        let chandler_kind = chandler_mode_convert(chandler_mode);
        self.marshal_entrance.marshal_task_start(
            chandler_cancellation,
            move |chandler_flag| {
                if chandler_flag.load(Ordering::SeqCst) {
                    return None;
                }
                match chandler_supply.chandler_install_port.chandler_install_run(
                    chandler_kind,
                    chandler_progress.as_ref(),
                    &chandler_flag,
                ) {
                    Ok(chandler_status) => {
                        if chandler_flag.load(Ordering::SeqCst) {
                            None
                        } else {
                            Some(Ok(chandler_status_convert(chandler_status)))
                        }
                    }
                    Err(DomainRefusal::ChandlerReasonCancellation) => None,
                    Err(chandler_refusal) => Some(Err(chandler_refusal_convert(chandler_refusal))),
                }
            },
            chandler_wake,
        )
    }

    fn chandler_install_cancel(&self, chandler_token: MarshalToken) -> MarshalStatus {
        self.marshal_entrance.marshal_task_cancel(chandler_token)
    }

    fn chandler_drain_run(
        &self,
        chandler_token_list: &[MarshalToken],
        chandler_timeout: u64,
    ) -> Vec<MarshalStatus> {
        self.marshal_entrance
            .marshal_drain_run(chandler_token_list, chandler_timeout)
    }
}

fn chandler_mode_convert(chandler_mode: ChandlerMode) -> DomainMode {
    match chandler_mode {
        ChandlerMode::ChandlerFlyleafMode => DomainMode::ChandlerFlyleafMode,
        ChandlerMode::ChandlerSystemMode => DomainMode::ChandlerSystemMode,
    }
}

fn chandler_status_convert(chandler_status: DomainStatus) -> ChandlerStatus {
    ChandlerStatus {
        chandler_installed_flag: chandler_status.chandler_installed_flag,
        chandler_root_folder: chandler_status.chandler_root_folder,
        chandler_library_folder: chandler_status.chandler_library_folder,
    }
}

fn chandler_refusal_convert(chandler_refusal: DomainRefusal) -> ChandlerRefusal {
    match chandler_refusal {
        DomainRefusal::ChandlerReasonDependency(chandler_detail) => {
            ChandlerRefusal::ChandlerReasonDependency(chandler_detail)
        }
        DomainRefusal::ChandlerReasonTransfer(chandler_detail) => {
            ChandlerRefusal::ChandlerReasonTransfer(chandler_detail)
        }
        DomainRefusal::ChandlerReasonAsset(chandler_detail) => {
            ChandlerRefusal::ChandlerReasonAsset(chandler_detail)
        }
        DomainRefusal::ChandlerReasonShader(chandler_detail) => {
            ChandlerRefusal::ChandlerReasonShader(chandler_detail)
        }
        DomainRefusal::ChandlerReasonLibrary(chandler_detail) => {
            ChandlerRefusal::ChandlerReasonLibrary(chandler_detail)
        }
        DomainRefusal::ChandlerReasonOccupancy(chandler_detail) => {
            ChandlerRefusal::ChandlerReasonOccupancy(chandler_detail)
        }
        DomainRefusal::ChandlerReasonCancellation => ChandlerRefusal::ChandlerReasonCancellation,
    }
}
