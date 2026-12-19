use alloc::string::String;
use core::sync::atomic::AtomicBool;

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
pub struct ChandlerAsset {
    pub chandler_asset_name: String,
    pub chandler_asset_address: String,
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

pub trait ChandlerStorePort: Send + Sync {
    fn chandler_status_read(
        &self,
        chandler_mode: ChandlerMode,
    ) -> Result<ChandlerStatus, ChandlerRefusal>;

    fn chandler_folder_prepare(
        &self,
        chandler_mode: ChandlerMode,
    ) -> Result<String, ChandlerRefusal>;
}

pub trait ChandlerInstallPort: Send + Sync {
    fn chandler_install_run(
        &self,
        chandler_mode: ChandlerMode,
        chandler_progress: &dyn Fn(f64),
        chandler_cancellation: &AtomicBool,
    ) -> Result<ChandlerStatus, ChandlerRefusal>;
}

pub trait ChandlerContract {
    fn chandler_asset_select(
        chandler_assets: &[ChandlerAsset],
    ) -> Result<ChandlerAsset, ChandlerRefusal>;

    fn chandler_archive_resolve(chandler_address: &str) -> String;

    fn chandler_shader_match(chandler_content: &str) -> bool;

    fn chandler_shader_apply(chandler_content: &str) -> Result<Option<String>, ChandlerRefusal>;
}
