pub mod contract;

use alloc::string::{String, ToString};
use alloc::sync::Arc;
use alloc::vec::Vec;

use cadroue_domain::spectrum::contract::{
    SpectrumDiskState, SpectrumFileData, SpectrumRefusal, SpectrumStorePort,
};
use serde::{Deserialize, Serialize};

use crate::spectrum::contract::{SpectrumContract, SpectrumWorldFailure, SpectrumWorldPort};

#[derive(Deserialize, Serialize)]
struct SpectrumFileBody {
    #[serde(rename = "Name", default)]
    spectrum_body_name: String,
    #[serde(rename = "Colors", default)]
    spectrum_body_colors: Vec<String>,
}

pub struct SpectrumEntrance {
    spectrum_entrance_world: Arc<dyn SpectrumWorldPort>,
}

impl SpectrumContract for SpectrumEntrance {
    fn spectrum_entrance_create(spectrum_world: Arc<dyn SpectrumWorldPort>) -> Self {
        Self {
            spectrum_entrance_world: spectrum_world,
        }
    }
}

impl SpectrumStorePort for SpectrumEntrance {
    fn spectrum_state_read(&self) -> Result<SpectrumDiskState, SpectrumRefusal> {
        let spectrum_world_state = self
            .spectrum_entrance_world
            .spectrum_state_read()
            .map_err(spectrum_failure_convert)?;

        let spectrum_hidden_list = spectrum_world_state
            .spectrum_hidden_bytes
            .as_deref()
            .and_then(|spectrum_bytes| {
                serde_json::from_slice::<Vec<String>>(spectrum_prefix_remove(spectrum_bytes)).ok()
            })
            .unwrap_or_default();

        let mut spectrum_file_data = Vec::new();
        for spectrum_file in spectrum_world_state.spectrum_file_list {
            let Ok(spectrum_body) = serde_json::from_slice::<SpectrumFileBody>(
                spectrum_prefix_remove(&spectrum_file.spectrum_file_bytes),
            ) else {
                continue;
            };
            spectrum_file_data.push(SpectrumFileData {
                spectrum_file_name: spectrum_body.spectrum_body_name,
                spectrum_file_colors: spectrum_body.spectrum_body_colors,
                spectrum_file_path: spectrum_file.spectrum_file_path,
            });
        }

        Ok(SpectrumDiskState {
            spectrum_state_folder: spectrum_world_state.spectrum_state_folder,
            spectrum_hidden_list,
            spectrum_file_data,
        })
    }

    fn spectrum_file_read(&self, spectrum_path: &str) -> Result<SpectrumFileData, SpectrumRefusal> {
        let spectrum_bytes = self
            .spectrum_entrance_world
            .spectrum_file_read(spectrum_path)
            .map_err(|_| SpectrumRefusal::SpectrumRefusalValidity)?;
        let spectrum_body: SpectrumFileBody =
            serde_json::from_slice(spectrum_prefix_remove(&spectrum_bytes))
                .map_err(|_| SpectrumRefusal::SpectrumRefusalValidity)?;
        Ok(SpectrumFileData {
            spectrum_file_name: spectrum_body.spectrum_body_name,
            spectrum_file_colors: spectrum_body.spectrum_body_colors,
            spectrum_file_path: String::from(spectrum_path),
        })
    }

    fn spectrum_file_import(
        &self,
        spectrum_source: &str,
        spectrum_file_name: &str,
    ) -> Result<String, SpectrumRefusal> {
        self.spectrum_entrance_world
            .spectrum_file_import(spectrum_source, spectrum_file_name)
            .map_err(spectrum_failure_convert)
    }

    fn spectrum_file_save(
        &self,
        spectrum_target: &str,
        spectrum_name: &str,
        spectrum_colors: &[String],
    ) -> Result<(), SpectrumRefusal> {
        let spectrum_body = SpectrumFileBody {
            spectrum_body_name: String::from(spectrum_name),
            spectrum_body_colors: spectrum_colors.to_vec(),
        };
        let spectrum_bytes =
            serde_json::to_vec_pretty(&spectrum_body).map_err(|spectrum_error| {
                SpectrumRefusal::SpectrumRefusalStorage(spectrum_error.to_string())
            })?;
        self.spectrum_entrance_world
            .spectrum_file_write(spectrum_target, &spectrum_bytes)
            .map_err(spectrum_failure_convert)
    }

    fn spectrum_hidden_save(&self, spectrum_hidden_list: &[String]) -> Result<(), SpectrumRefusal> {
        let spectrum_bytes =
            serde_json::to_vec_pretty(spectrum_hidden_list).map_err(|spectrum_error| {
                SpectrumRefusal::SpectrumRefusalStorage(spectrum_error.to_string())
            })?;
        self.spectrum_entrance_world
            .spectrum_hidden_write(&spectrum_bytes)
            .map_err(spectrum_failure_convert)
    }

    fn spectrum_file_remove(&self, spectrum_path: &str) -> Result<(), SpectrumRefusal> {
        self.spectrum_entrance_world
            .spectrum_file_remove(spectrum_path)
            .map_err(spectrum_failure_convert)
    }
}

fn spectrum_prefix_remove(spectrum_bytes: &[u8]) -> &[u8] {
    spectrum_bytes
        .strip_prefix(&[0xEF, 0xBB, 0xBF])
        .unwrap_or(spectrum_bytes)
}

fn spectrum_failure_convert(spectrum_failure: SpectrumWorldFailure) -> SpectrumRefusal {
    match spectrum_failure {
        SpectrumWorldFailure::SpectrumWorldUnavailability => {
            SpectrumRefusal::SpectrumRefusalStorage(String::from("workspace unavailable"))
        }
        SpectrumWorldFailure::SpectrumWorldStorage(spectrum_detail) => {
            SpectrumRefusal::SpectrumRefusalStorage(spectrum_detail)
        }
    }
}
