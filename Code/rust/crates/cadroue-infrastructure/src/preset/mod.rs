mod codec;
pub mod contract;
mod native;

use alloc::{string::String, sync::Arc, vec::Vec};

use cadroue_domain::preset::contract::{PresetDocument, PresetStorePort, PresetStoreRefusal};

use crate::preset::contract::{PresetContract, PresetFilePort, PresetFileRefusal};

pub struct PresetEntrance {
    preset_entrance_file: Arc<dyn PresetFilePort>,
}

impl PresetContract for PresetEntrance {
    fn preset_entrance_create(preset_file: Arc<dyn PresetFilePort>) -> Self {
        PresetEntrance {
            preset_entrance_file: preset_file,
        }
    }
}

impl PresetStorePort for PresetEntrance {
    fn preset_path_resolve(&self) -> Result<String, PresetStoreRefusal> {
        self.preset_entrance_file
            .preset_path_read("LExportSpecificPresets.json")
            .map_err(preset_refusal_read)
    }

    fn preset_native_load(&self) -> Result<Vec<PresetDocument>, PresetStoreRefusal> {
        native::preset_native_load(self.preset_entrance_file.preset_native_read())
    }

    fn preset_collection_load(
        &self,
        preset_store_path: &str,
    ) -> Result<Vec<PresetDocument>, PresetStoreRefusal> {
        let preset_store_path = preset_path_check(preset_store_path, "preset store path is empty")?;
        let preset_content = self
            .preset_entrance_file
            .preset_collection_read(preset_store_path)
            .map_err(preset_refusal_read)?;
        match preset_content {
            None => Ok(Vec::new()),
            Some(preset_content) => codec::preset_collection_parse(&preset_content),
        }
    }

    fn preset_collection_save(
        &self,
        preset_store_path: &str,
        preset_operation: &mut dyn FnMut(Vec<PresetDocument>) -> Option<Vec<PresetDocument>>,
    ) -> Result<(), PresetStoreRefusal> {
        let preset_store_path = preset_path_check(preset_store_path, "preset store path is empty")?;
        let mut preset_failure: Option<PresetStoreRefusal> = None;
        let preset_file_result = self.preset_entrance_file.preset_collection_update(
            preset_store_path,
            &mut |preset_body| {
                let preset_stored_documents = match preset_body {
                    None => Vec::new(),
                    Some(preset_content) => match codec::preset_collection_parse(&preset_content) {
                        Ok(preset_documents) => preset_documents,
                        Err(preset_refusal) => {
                            preset_failure = Some(preset_refusal);
                            return None;
                        }
                    },
                };
                let preset_next_documents = preset_operation(preset_stored_documents)?;
                match codec::preset_collection_format(&preset_next_documents) {
                    Ok(preset_next_content) => Some(preset_next_content),
                    Err(preset_refusal) => {
                        preset_failure = Some(preset_refusal);
                        None
                    }
                }
            },
        );
        if let Some(preset_refusal) = preset_failure {
            return Err(preset_refusal);
        }
        preset_file_result.map_err(preset_refusal_read)
    }

    fn preset_entry_import(&self, preset_path: &str) -> Result<PresetDocument, PresetStoreRefusal> {
        let preset_target_path = preset_path_check(preset_path, "preset path is empty")?;
        let preset_content = self
            .preset_entrance_file
            .preset_file_read(preset_target_path)
            .map_err(preset_refusal_read)?;
        codec::preset_entry_parse(&preset_content)
    }

    fn preset_entry_export(
        &self,
        preset_path: &str,
        preset_document: &PresetDocument,
    ) -> Result<(), PresetStoreRefusal> {
        let preset_target_path = preset_path_check(preset_path, "preset path is empty")?;
        let preset_content = codec::preset_entry_format(preset_document)?;
        self.preset_entrance_file
            .preset_file_write(
                preset_target_path,
                &preset_content,
                &self.preset_path_resolve()?,
            )
            .map_err(preset_refusal_read)
    }
}

fn preset_path_check<'path>(
    preset_path: &'path str,
    preset_message: &str,
) -> Result<&'path str, PresetStoreRefusal> {
    let preset_target_path = preset_path.trim();
    if preset_target_path.is_empty() {
        return Err(PresetStoreRefusal::PresetRefusalPort(String::from(
            preset_message,
        )));
    }
    Ok(preset_target_path)
}

fn preset_refusal_read(preset_refusal: PresetFileRefusal) -> PresetStoreRefusal {
    match preset_refusal {
        PresetFileRefusal::PresetFileFailure(preset_message) => {
            PresetStoreRefusal::PresetRefusalPort(preset_message)
        }
        PresetFileRefusal::PresetFileBlockage => PresetStoreRefusal::PresetRefusalBlockage,
        PresetFileRefusal::PresetFileAbsence => PresetStoreRefusal::PresetRefusalAbsence,
        PresetFileRefusal::PresetFileMalformation => PresetStoreRefusal::PresetRefusalMalformation,
    }
}
