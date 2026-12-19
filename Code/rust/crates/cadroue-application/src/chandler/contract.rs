use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use crate::marshal::contract::{MarshalStatus, MarshalToken, MarshalWake};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChandlerMode {
    ChandlerFlyleafMode,
    ChandlerSystemMode,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChandlerStatus {
    pub chandler_installed_flag: bool,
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

pub type ChandlerProgress = Arc<dyn Fn(f64) + Send + Sync>;
pub type ChandlerReply = Result<ChandlerStatus, ChandlerRefusal>;

pub trait ChandlerContract {
    fn chandler_status_read(
        &self,
        chandler_mode: ChandlerMode,
    ) -> Result<ChandlerStatus, ChandlerRefusal>;

    fn chandler_folder_prepare(
        &self,
        chandler_mode: ChandlerMode,
    ) -> Result<String, ChandlerRefusal>;

    fn chandler_install_run(
        &self,
        chandler_mode: ChandlerMode,
        chandler_progress: ChandlerProgress,
        chandler_wake: Option<MarshalWake<ChandlerReply>>,
    ) -> Result<MarshalToken, String>;

    fn chandler_install_cancel(&self, chandler_token: MarshalToken) -> MarshalStatus;

    fn chandler_drain_run(
        &self,
        chandler_token_list: &[MarshalToken],
        chandler_timeout: u64,
    ) -> Vec<MarshalStatus>;
}
