use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

use cadroue_domain::chandler::contract::{ChandlerMode, ChandlerRefusal};
use serde::{Deserialize, Serialize};

use crate::chandler::contract::{ChandlerWorldFailure, ChandlerWorldMode};

#[derive(Deserialize, Serialize)]
pub(super) struct ChandlerFlyleafBody {
    #[serde(rename = "LFlyleafAssemblyFolder", default)]
    pub(super) chandler_assembly_folder: String,
    #[serde(rename = "LFlyleafSourceFolder", default)]
    pub(super) chandler_source_folder: String,
}

#[derive(Deserialize, Serialize)]
pub(super) struct ChandlerSystemBody {
    #[serde(rename = "LMpvInstallFolder", default)]
    pub(super) chandler_library_folder: String,
}

#[derive(Deserialize)]
pub(super) struct ChandlerReleaseBody {
    #[serde(rename = "assets", default)]
    pub(super) chandler_release_assets: Vec<ChandlerAssetBody>,
}

#[derive(Deserialize)]
pub(super) struct ChandlerAssetBody {
    #[serde(rename = "name", default)]
    pub(super) chandler_body_name: String,
    #[serde(rename = "browser_download_url", default)]
    pub(super) chandler_body_address: String,
}

pub(super) fn chandler_mode_convert(chandler_mode: ChandlerMode) -> ChandlerWorldMode {
    match chandler_mode {
        ChandlerMode::ChandlerFlyleafMode => ChandlerWorldMode::ChandlerWorldFlyleaf,
        ChandlerMode::ChandlerSystemMode => ChandlerWorldMode::ChandlerWorldSystem,
    }
}

pub(super) fn chandler_cancellation_check(
    chandler_cancellation: &AtomicBool,
) -> Result<(), ChandlerRefusal> {
    if chandler_cancellation.load(Ordering::Acquire) {
        Err(ChandlerRefusal::ChandlerReasonCancellation)
    } else {
        Ok(())
    }
}

pub(super) fn chandler_path_build(chandler_root: &str, chandler_leaf: &str) -> String {
    if chandler_root.ends_with('\\') || chandler_root.ends_with('/') {
        format!("{chandler_root}{chandler_leaf}")
    } else if chandler_root.contains('\\') {
        format!("{chandler_root}\\{chandler_leaf}")
    } else {
        format!("{chandler_root}/{chandler_leaf}")
    }
}

pub(super) fn chandler_prefix_remove(chandler_bytes: &[u8]) -> &[u8] {
    chandler_bytes
        .strip_prefix(&[0xEF, 0xBB, 0xBF])
        .unwrap_or(chandler_bytes)
}

pub(super) fn chandler_failure_convert(chandler_failure: ChandlerWorldFailure) -> ChandlerRefusal {
    match chandler_failure {
        ChandlerWorldFailure::ChandlerWorldDependency(chandler_detail) => {
            ChandlerRefusal::ChandlerReasonDependency(chandler_detail)
        }
        ChandlerWorldFailure::ChandlerWorldTransfer(chandler_detail) => {
            ChandlerRefusal::ChandlerReasonTransfer(chandler_detail)
        }
        ChandlerWorldFailure::ChandlerWorldLibrary(chandler_detail) => {
            ChandlerRefusal::ChandlerReasonLibrary(chandler_detail)
        }
        ChandlerWorldFailure::ChandlerWorldOccupancy(chandler_detail) => {
            ChandlerRefusal::ChandlerReasonOccupancy(chandler_detail)
        }
        ChandlerWorldFailure::ChandlerWorldCancellation => {
            ChandlerRefusal::ChandlerReasonCancellation
        }
    }
}
