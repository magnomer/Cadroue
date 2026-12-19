use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::AtomicBool;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChandlerWorldMode {
    ChandlerWorldFlyleaf,
    ChandlerWorldSystem,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ChandlerWorldFailure {
    ChandlerWorldDependency(String),
    ChandlerWorldTransfer(String),
    ChandlerWorldLibrary(String),
    ChandlerWorldOccupancy(String),
    ChandlerWorldCancellation,
}

pub trait ChandlerWorldPort: Send + Sync {
    fn chandler_root_read(
        &self,
        chandler_mode: ChandlerWorldMode,
    ) -> Result<String, ChandlerWorldFailure>;

    fn chandler_folder_prepare(
        &self,
        chandler_mode: ChandlerWorldMode,
    ) -> Result<String, ChandlerWorldFailure>;

    fn chandler_file_read(
        &self,
        chandler_path: &str,
    ) -> Result<Option<Vec<u8>>, ChandlerWorldFailure>;

    fn chandler_file_write(
        &self,
        chandler_path: &str,
        chandler_bytes: &[u8],
    ) -> Result<(), ChandlerWorldFailure>;

    fn chandler_file_remove(&self, chandler_path: &str) -> Result<(), ChandlerWorldFailure>;

    fn chandler_folder_validate(
        &self,
        chandler_mode: ChandlerWorldMode,
        chandler_folder: &str,
    ) -> Result<bool, ChandlerWorldFailure>;

    fn chandler_source_clone(
        &self,
        chandler_root: &str,
        chandler_source: &str,
        chandler_repository: &str,
        chandler_cancellation: &AtomicBool,
    ) -> Result<(), ChandlerWorldFailure>;

    fn chandler_source_read(
        &self,
        chandler_source: &str,
    ) -> Result<Vec<String>, ChandlerWorldFailure>;

    fn chandler_source_build(
        &self,
        chandler_source: &str,
        chandler_cancellation: &AtomicBool,
    ) -> Result<(), ChandlerWorldFailure>;

    fn chandler_assembly_copy(
        &self,
        chandler_root: &str,
        chandler_source: &str,
    ) -> Result<Option<String>, ChandlerWorldFailure>;

    fn chandler_release_read(
        &self,
        chandler_address: &str,
        chandler_cancellation: &AtomicBool,
    ) -> Result<Vec<u8>, ChandlerWorldFailure>;

    fn chandler_download_run(
        &self,
        chandler_address: &str,
        chandler_target: &str,
        chandler_progress: &dyn Fn(u64, Option<u64>),
        chandler_cancellation: &AtomicBool,
    ) -> Result<(), ChandlerWorldFailure>;

    fn chandler_extract_run(
        &self,
        chandler_archive: &str,
        chandler_target: &str,
        chandler_cancellation: &AtomicBool,
    ) -> Result<(), ChandlerWorldFailure>;
}

pub trait ChandlerContract: Sized {
    fn chandler_entrance_create(chandler_world: Arc<dyn ChandlerWorldPort>) -> Self;
}
