use alloc::string::String;

use crate::wharf::contract::{WharfAllocation, WharfCleanup};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DockVerification {
    DockPresence(i64),
    DockAbsence(&'static str),
    DockFailure(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DockRecovery {
    DockBackupAbsence,
    DockBackupCompletion,
    DockBackupOccupation,
    DockBackupFailure(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DockPlacement {
    DockPublication {
        dock_output_path: String,
        dock_output_name: String,
    },
    DockFailure {
        dock_failure_reason: String,
        dock_retained_path: Option<String>,
        dock_backup_path: Option<String>,
        dock_recovery: DockRecovery,
    },
}

pub trait DockContract {
    fn dock_output_publish(
        &self,
        dock_allocation: &WharfAllocation,
        dock_cleanup: &mut WharfCleanup,
    ) -> DockPlacement;

    fn dock_output_read(&self, dock_output: &str) -> DockVerification;
}
