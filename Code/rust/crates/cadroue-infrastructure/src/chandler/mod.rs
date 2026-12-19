mod body;
pub mod contract;

use alloc::string::{String, ToString};
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::AtomicBool;

use cadroue_domain::chandler::ChandlerEntrance as ChandlerDomain;
use cadroue_domain::chandler::contract::{
    ChandlerAsset, ChandlerContract as _, ChandlerInstallPort, ChandlerMode, ChandlerRefusal,
    ChandlerStatus, ChandlerStorePort,
};
use serde::Serialize;

use crate::chandler::body::{
    ChandlerFlyleafBody, ChandlerReleaseBody, ChandlerSystemBody, chandler_cancellation_check,
    chandler_failure_convert, chandler_mode_convert, chandler_path_build, chandler_prefix_remove,
};
use crate::chandler::contract::{ChandlerContract, ChandlerWorldMode, ChandlerWorldPort};

const CHANDLER_FLYLEAF_FILE: &str = "local-flyleaf.json";
const CHANDLER_SYSTEM_FILE: &str = "local-mpv.json";
const CHANDLER_SOURCE_NAME: &str = "source";
const CHANDLER_LIBRARY_NAME: &str = "runtime";
const CHANDLER_FLYLEAF_REPOSITORY: &str = "https://github.com/SuRGeoNix/Flyleaf.git";
const CHANDLER_RELEASE_ADDRESS: &str =
    "https://api.github.com/repos/zhongfly/mpv-winbuild/releases/latest";

pub struct ChandlerEntrance {
    chandler_entrance_world: Arc<dyn ChandlerWorldPort>,
}

impl ChandlerContract for ChandlerEntrance {
    fn chandler_entrance_create(chandler_world: Arc<dyn ChandlerWorldPort>) -> Self {
        Self {
            chandler_entrance_world: chandler_world,
        }
    }
}

impl ChandlerStorePort for ChandlerEntrance {
    fn chandler_status_read(
        &self,
        chandler_mode: ChandlerMode,
    ) -> Result<ChandlerStatus, ChandlerRefusal> {
        let chandler_root_folder = self
            .chandler_entrance_world
            .chandler_root_read(chandler_mode_convert(chandler_mode))
            .map_err(chandler_failure_convert)?;
        let chandler_library_folder = match chandler_mode {
            ChandlerMode::ChandlerFlyleafMode => {
                self.chandler_flyleaf_read(&chandler_root_folder)?
            }
            ChandlerMode::ChandlerSystemMode => self.chandler_system_read(&chandler_root_folder)?,
        };
        Ok(ChandlerStatus {
            chandler_installed_flag: chandler_library_folder.is_some(),
            chandler_root_folder,
            chandler_library_folder,
        })
    }

    fn chandler_folder_prepare(
        &self,
        chandler_mode: ChandlerMode,
    ) -> Result<String, ChandlerRefusal> {
        self.chandler_entrance_world
            .chandler_folder_prepare(chandler_mode_convert(chandler_mode))
            .map_err(chandler_failure_convert)
    }
}

impl ChandlerInstallPort for ChandlerEntrance {
    fn chandler_install_run(
        &self,
        chandler_mode: ChandlerMode,
        chandler_progress: &dyn Fn(f64),
        chandler_cancellation: &AtomicBool,
    ) -> Result<ChandlerStatus, ChandlerRefusal> {
        match chandler_mode {
            ChandlerMode::ChandlerFlyleafMode => {
                self.chandler_flyleaf_run(chandler_progress, chandler_cancellation)
            }
            ChandlerMode::ChandlerSystemMode => {
                self.chandler_system_run(chandler_progress, chandler_cancellation)
            }
        }
    }
}

impl ChandlerEntrance {
    fn chandler_flyleaf_read(
        &self,
        chandler_root_folder: &str,
    ) -> Result<Option<String>, ChandlerRefusal> {
        let chandler_file_path = chandler_path_build(chandler_root_folder, CHANDLER_FLYLEAF_FILE);
        let Some(chandler_bytes) = self
            .chandler_entrance_world
            .chandler_file_read(&chandler_file_path)
            .map_err(chandler_failure_convert)?
        else {
            return Ok(None);
        };
        let Ok(chandler_body) =
            serde_json::from_slice::<ChandlerFlyleafBody>(chandler_prefix_remove(&chandler_bytes))
        else {
            return Ok(None);
        };
        if !chandler_body.chandler_assembly_folder.trim().is_empty()
            && self.chandler_folder_check(
                ChandlerWorldMode::ChandlerWorldFlyleaf,
                &chandler_body.chandler_assembly_folder,
            )?
        {
            return Ok(Some(chandler_body.chandler_assembly_folder));
        }
        if !chandler_body.chandler_source_folder.trim().is_empty()
            && let Some(chandler_library_folder) = self
                .chandler_entrance_world
                .chandler_assembly_copy(chandler_root_folder, &chandler_body.chandler_source_folder)
                .map_err(chandler_failure_convert)?
            && self.chandler_folder_check(
                ChandlerWorldMode::ChandlerWorldFlyleaf,
                &chandler_library_folder,
            )?
        {
            let chandler_updated_body = ChandlerFlyleafBody {
                chandler_assembly_folder: chandler_library_folder.clone(),
                chandler_source_folder: chandler_body.chandler_source_folder,
            };
            self.chandler_json_write(&chandler_file_path, &chandler_updated_body)?;
            return Ok(Some(chandler_library_folder));
        }
        Ok(None)
    }

    fn chandler_system_read(
        &self,
        chandler_root_folder: &str,
    ) -> Result<Option<String>, ChandlerRefusal> {
        let chandler_file_path = chandler_path_build(chandler_root_folder, CHANDLER_SYSTEM_FILE);
        let Some(chandler_bytes) = self
            .chandler_entrance_world
            .chandler_file_read(&chandler_file_path)
            .map_err(chandler_failure_convert)?
        else {
            return Ok(None);
        };
        let Ok(chandler_body) =
            serde_json::from_slice::<ChandlerSystemBody>(chandler_prefix_remove(&chandler_bytes))
        else {
            return Ok(None);
        };
        if !chandler_body.chandler_library_folder.trim().is_empty()
            && self.chandler_folder_check(
                ChandlerWorldMode::ChandlerWorldSystem,
                &chandler_body.chandler_library_folder,
            )?
        {
            return Ok(Some(chandler_body.chandler_library_folder));
        }
        Ok(None)
    }

    fn chandler_flyleaf_run(
        &self,
        chandler_progress: &dyn Fn(f64),
        chandler_cancellation: &AtomicBool,
    ) -> Result<ChandlerStatus, ChandlerRefusal> {
        chandler_progress(0.0);
        chandler_cancellation_check(chandler_cancellation)?;
        let chandler_root_folder = self
            .chandler_entrance_world
            .chandler_folder_prepare(ChandlerWorldMode::ChandlerWorldFlyleaf)
            .map_err(chandler_failure_convert)?;
        let chandler_source_folder =
            chandler_path_build(&chandler_root_folder, CHANDLER_SOURCE_NAME);
        self.chandler_entrance_world
            .chandler_source_clone(
                &chandler_root_folder,
                &chandler_source_folder,
                CHANDLER_FLYLEAF_REPOSITORY,
                chandler_cancellation,
            )
            .map_err(chandler_failure_convert)?;
        chandler_progress(0.2);
        chandler_cancellation_check(chandler_cancellation)?;

        self.chandler_shader_update(&chandler_source_folder, chandler_cancellation)?;
        chandler_progress(0.25);
        chandler_cancellation_check(chandler_cancellation)?;

        self.chandler_entrance_world
            .chandler_source_build(&chandler_source_folder, chandler_cancellation)
            .map_err(chandler_failure_convert)?;
        chandler_progress(0.95);
        chandler_cancellation_check(chandler_cancellation)?;

        let Some(chandler_library_folder) = self
            .chandler_entrance_world
            .chandler_assembly_copy(&chandler_root_folder, &chandler_source_folder)
            .map_err(chandler_failure_convert)?
        else {
            return Err(ChandlerRefusal::ChandlerReasonLibrary(String::from(
                "Built FlyleafLib.dll was not found.",
            )));
        };
        if !self.chandler_folder_check(
            ChandlerWorldMode::ChandlerWorldFlyleaf,
            &chandler_library_folder,
        )? {
            return Err(ChandlerRefusal::ChandlerReasonLibrary(String::from(
                "FlyleafLib.dll or FlyleafLib.deps.json was not found after build.",
            )));
        }
        let chandler_file_path = chandler_path_build(&chandler_root_folder, CHANDLER_FLYLEAF_FILE);
        let chandler_body = ChandlerFlyleafBody {
            chandler_assembly_folder: chandler_library_folder.clone(),
            chandler_source_folder,
        };
        self.chandler_json_write(&chandler_file_path, &chandler_body)?;
        chandler_progress(1.0);
        Ok(ChandlerStatus {
            chandler_installed_flag: true,
            chandler_root_folder,
            chandler_library_folder: Some(chandler_library_folder),
        })
    }

    fn chandler_shader_update(
        &self,
        chandler_source_folder: &str,
        chandler_cancellation: &AtomicBool,
    ) -> Result<(), ChandlerRefusal> {
        let chandler_file_list = self
            .chandler_entrance_world
            .chandler_source_read(chandler_source_folder)
            .map_err(chandler_failure_convert)?;
        for chandler_file_path in chandler_file_list {
            chandler_cancellation_check(chandler_cancellation)?;
            let Some(chandler_bytes) = self
                .chandler_entrance_world
                .chandler_file_read(&chandler_file_path)
                .map_err(chandler_failure_convert)?
            else {
                continue;
            };
            let Ok(chandler_content) = core::str::from_utf8(&chandler_bytes) else {
                continue;
            };
            if !ChandlerDomain::chandler_shader_match(chandler_content) {
                continue;
            }
            if let Some(chandler_updated_content) =
                ChandlerDomain::chandler_shader_apply(chandler_content)?
            {
                self.chandler_entrance_world
                    .chandler_file_write(&chandler_file_path, chandler_updated_content.as_bytes())
                    .map_err(chandler_failure_convert)?;
            }
            return Ok(());
        }
        Err(ChandlerRefusal::ChandlerReasonShader(String::from(
            "Flyleaf contrast shader source was not found.",
        )))
    }

    fn chandler_system_run(
        &self,
        chandler_progress: &dyn Fn(f64),
        chandler_cancellation: &AtomicBool,
    ) -> Result<ChandlerStatus, ChandlerRefusal> {
        chandler_progress(0.0);
        chandler_cancellation_check(chandler_cancellation)?;
        let chandler_root_folder = self
            .chandler_entrance_world
            .chandler_folder_prepare(ChandlerWorldMode::ChandlerWorldSystem)
            .map_err(chandler_failure_convert)?;
        let chandler_library_folder =
            chandler_path_build(&chandler_root_folder, CHANDLER_LIBRARY_NAME);
        let chandler_asset = self.chandler_asset_read(chandler_cancellation)?;
        let chandler_archive_name =
            ChandlerDomain::chandler_archive_resolve(&chandler_asset.chandler_asset_address);
        let chandler_archive_path =
            chandler_path_build(&chandler_root_folder, &chandler_archive_name);

        chandler_progress(0.05);
        chandler_cancellation_check(chandler_cancellation)?;
        let chandler_download_result = self.chandler_entrance_world.chandler_download_run(
            &chandler_asset.chandler_asset_address,
            &chandler_archive_path,
            &|chandler_received_bytes, chandler_total| {
                if let Some(chandler_total_bytes) = chandler_total
                    && chandler_total_bytes > 0
                {
                    let chandler_ratio = (chandler_received_bytes as f64
                        / chandler_total_bytes as f64)
                        .clamp(0.0, 1.0);
                    chandler_progress(0.05 + 0.80 * chandler_ratio);
                }
            },
            chandler_cancellation,
        );
        if let Err(chandler_failure) = chandler_download_result {
            let _ = self
                .chandler_entrance_world
                .chandler_file_remove(&chandler_archive_path);
            return Err(chandler_failure_convert(chandler_failure));
        }

        chandler_progress(0.85);
        if let Err(chandler_refusal) = chandler_cancellation_check(chandler_cancellation) {
            let _ = self
                .chandler_entrance_world
                .chandler_file_remove(&chandler_archive_path);
            return Err(chandler_refusal);
        }

        let chandler_extract_result = self.chandler_entrance_world.chandler_extract_run(
            &chandler_archive_path,
            &chandler_library_folder,
            chandler_cancellation,
        );
        let _ = self
            .chandler_entrance_world
            .chandler_file_remove(&chandler_archive_path);
        chandler_extract_result.map_err(chandler_failure_convert)?;

        chandler_progress(0.95);
        chandler_cancellation_check(chandler_cancellation)?;
        if !self.chandler_folder_check(
            ChandlerWorldMode::ChandlerWorldSystem,
            &chandler_library_folder,
        )? {
            return Err(ChandlerRefusal::ChandlerReasonLibrary(String::from(
                "libmpv-2.dll was not found in the mpv archive.",
            )));
        }

        let chandler_file_path = chandler_path_build(&chandler_root_folder, CHANDLER_SYSTEM_FILE);
        let chandler_body = ChandlerSystemBody {
            chandler_library_folder: chandler_library_folder.clone(),
        };
        self.chandler_json_write(&chandler_file_path, &chandler_body)?;
        chandler_progress(1.0);
        Ok(ChandlerStatus {
            chandler_installed_flag: true,
            chandler_root_folder,
            chandler_library_folder: Some(chandler_library_folder),
        })
    }

    fn chandler_asset_read(
        &self,
        chandler_cancellation: &AtomicBool,
    ) -> Result<ChandlerAsset, ChandlerRefusal> {
        let chandler_release_bytes = self
            .chandler_entrance_world
            .chandler_release_read(CHANDLER_RELEASE_ADDRESS, chandler_cancellation)
            .map_err(chandler_failure_convert)?;
        let chandler_release_body: ChandlerReleaseBody =
            serde_json::from_slice(chandler_prefix_remove(&chandler_release_bytes)).map_err(
                |chandler_error| ChandlerRefusal::ChandlerReasonAsset(chandler_error.to_string()),
            )?;
        let chandler_assets: Vec<ChandlerAsset> = chandler_release_body
            .chandler_release_assets
            .into_iter()
            .map(|chandler_item| ChandlerAsset {
                chandler_asset_name: chandler_item.chandler_body_name,
                chandler_asset_address: chandler_item.chandler_body_address,
            })
            .collect();
        ChandlerDomain::chandler_asset_select(&chandler_assets)
    }

    fn chandler_folder_check(
        &self,
        chandler_mode: ChandlerWorldMode,
        chandler_folder: &str,
    ) -> Result<bool, ChandlerRefusal> {
        self.chandler_entrance_world
            .chandler_folder_validate(chandler_mode, chandler_folder)
            .map_err(chandler_failure_convert)
    }

    fn chandler_json_write<Item: Serialize>(
        &self,
        chandler_path: &str,
        chandler_body: &Item,
    ) -> Result<(), ChandlerRefusal> {
        let chandler_bytes =
            serde_json::to_vec_pretty(chandler_body).map_err(|chandler_error| {
                ChandlerRefusal::ChandlerReasonOccupancy(chandler_error.to_string())
            })?;
        self.chandler_entrance_world
            .chandler_file_write(chandler_path, &chandler_bytes)
            .map_err(chandler_failure_convert)
    }
}
