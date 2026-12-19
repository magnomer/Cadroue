use alloc::string::String;
use alloc::sync::Arc;

pub use crate::chandler::{ChandlerDrain, ChandlerSession};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChandlerMode {
    ChandlerFlyleafMode,
    ChandlerSystemMode,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChandlerStatus {
    pub chandler_installed_flag: bool,
    pub chandler_running_flag: bool,
    pub chandler_ratio: f64,
    pub chandler_root_folder: String,
    pub chandler_library_folder: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ChandlerRefusal {
    ChandlerReasonDependency(String),
    ChandlerReasonTransfer(String),
    ChandlerReasonAsset(String),
    ChandlerReasonShader(String),
    ChandlerReasonLibrary(String),
    ChandlerReasonOccupancy(String),
    ChandlerReasonCancellation,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChandlerReport {
    ChandlerRatioNotice {
        chandler_ratio: f64,
    },
    ChandlerCompletionNotice {
        chandler_reply: Result<(bool, String, Option<String>), ChandlerRefusal>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ChandlerNotice {
    ChandlerNoticeRatio {
        chandler_mode: ChandlerMode,
        chandler_ratio: u64,
    },
    ChandlerNoticeCompletion {
        chandler_mode: ChandlerMode,
        chandler_installed_flag: bool,
        chandler_root_folder: String,
        chandler_library_folder: Option<String>,
    },
    ChandlerNoticeFailure {
        chandler_mode: ChandlerMode,
        chandler_refusal: ChandlerRefusal,
    },
    ChandlerNoticeCancellation {
        chandler_mode: ChandlerMode,
    },
}

pub type ChandlerWake = Arc<dyn Fn(ChandlerMode, u64, ChandlerReport) + Send + Sync>;

pub trait ChandlerContract {
    fn chandler_create(
        &self,
        chandler_unit: cadroue_application::chandler::ChandlerEntrance,
        chandler_wake: Option<ChandlerWake>,
    ) -> ChandlerSession;

    fn chandler_status_read(
        &self,
        chandler_session: &ChandlerSession,
        chandler_mode: ChandlerMode,
    ) -> Result<ChandlerStatus, ChandlerRefusal>;

    fn chandler_folder_prepare(
        &self,
        chandler_session: &ChandlerSession,
        chandler_mode: ChandlerMode,
    ) -> Result<String, ChandlerRefusal>;

    fn chandler_install_start(
        &self,
        chandler_session: &mut ChandlerSession,
        chandler_mode: ChandlerMode,
    ) -> Result<(), ChandlerRefusal>;

    fn chandler_install_cancel(
        &self,
        chandler_session: &mut ChandlerSession,
        chandler_mode: ChandlerMode,
    ) -> bool;

    fn chandler_finish(
        &self,
        chandler_session: &mut ChandlerSession,
        chandler_mode: ChandlerMode,
        chandler_serial: u64,
        chandler_report: ChandlerReport,
    ) -> Option<ChandlerNotice>;

    fn chandler_close(&self, chandler_session: &mut ChandlerSession) -> ChandlerDrain;

    fn chandler_drain_run(&self, chandler_drain: ChandlerDrain);

    fn chandler_running_check(&self, chandler_session: &ChandlerSession) -> bool;
}
