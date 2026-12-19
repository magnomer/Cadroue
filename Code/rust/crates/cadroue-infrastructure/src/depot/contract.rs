use alloc::{string::String, sync::Arc, vec::Vec};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DepotWorldFailure {
    DepotConflict,
    DepotCorruption,
    DepotUnavailability,
    DepotUncertainty,
    DepotExhaustion,
    DepotRefusal,
}

pub trait DepotWorldPort: Send + Sync {
    fn depot_number_create(&self) -> Result<[u8; 16], DepotWorldFailure>;

    fn depot_snapshot_read(&self) -> Result<Option<Vec<u8>>, DepotWorldFailure>;

    fn depot_snapshot_create(&self, depot_bytes: &[u8]) -> Result<(), DepotWorldFailure>;

    fn depot_snapshot_replace(
        &self,
        depot_expected_bytes: &[u8],
        depot_candidate: &[u8],
    ) -> Result<(), DepotWorldFailure>;

    fn depot_file_exist(&self, depot_path: &str) -> bool;

    fn depot_file_measure(&self, depot_path: &str) -> Option<u64>;

    fn depot_folder_prepare(&self, depot_folder: &str) -> Result<(), String>;

    fn depot_folder_claim(&self, depot_folder: &str) -> Result<(), String>;

    fn depot_file_claim(&self, depot_path: &str) -> Result<bool, String>;

    fn depot_file_write(&self, depot_path: &str, depot_bytes: &[u8]) -> Result<(), String>;

    fn depot_file_copy(&self, depot_source: &str, depot_target: &str) -> Result<(), String>;

    fn depot_file_move(
        &self,
        depot_source: &str,
        depot_target: &str,
        depot_replacement: bool,
    ) -> Result<(), String>;

    fn depot_file_remove(&self, depot_path: &str) -> Result<(), String>;

    fn depot_folder_clear(&self, depot_folder: &str) -> Result<(), String>;
}

pub trait DepotContract: Sized {
    fn depot_entrance_create(depot_world: Arc<dyn DepotWorldPort>) -> Self;
}
