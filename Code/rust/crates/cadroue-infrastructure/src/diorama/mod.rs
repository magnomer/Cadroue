mod codec;
mod color;
pub mod contract;
mod inspector;
mod retention;

use alloc::{string::String, sync::Arc, vec::Vec};

use cadroue_domain::diorama::contract::{
    DioramaContract as _, DioramaDocument, DioramaStatus, DioramaStorePort, DioramaStoreRefusal,
};

use crate::diorama::contract::{
    DioramaContract, DioramaFileRefusal, DioramaState, DioramaWorldPort,
};

pub struct DioramaEntrance {
    diorama_entrance_world: Arc<dyn DioramaWorldPort>,
}

impl DioramaContract for DioramaEntrance {
    fn diorama_entrance_create(diorama_world: Arc<dyn DioramaWorldPort>) -> Self {
        DioramaEntrance {
            diorama_entrance_world: diorama_world,
        }
    }
}

impl DioramaStorePort for DioramaEntrance {
    fn diorama_catalogue_load(
        &self,
    ) -> Result<(DioramaStatus, Vec<DioramaDocument>), DioramaStoreRefusal> {
        let (diorama_state, diorama_items) = self
            .diorama_entrance_world
            .diorama_catalogue_load()
            .map_err(diorama_refusal_convert)?;
        let mut diorama_documents = Vec::with_capacity(diorama_items.len());
        for diorama_item in diorama_items {
            let mut diorama_document = diorama_scene_parse(&diorama_item.diorama_item_content)?;
            if diorama_document.diorama_name.trim().is_empty() {
                diorama_document.diorama_name = diorama_item.diorama_item_name;
            }
            diorama_documents.push(diorama_document);
        }
        Ok((diorama_status_convert(diorama_state), diorama_documents))
    }

    fn diorama_startup_load(&self) -> Result<Option<DioramaDocument>, DioramaStoreRefusal> {
        self.diorama_entrance_world
            .diorama_startup_load()
            .map_err(diorama_refusal_convert)?
            .as_deref()
            .map(diorama_scene_parse)
            .transpose()
    }

    fn diorama_startup_save(
        &self,
        diorama_document: &DioramaDocument,
    ) -> Result<(), DioramaStoreRefusal> {
        cadroue_domain::diorama::DioramaEntrance::diorama_scene_check(diorama_document)?;
        self.diorama_entrance_world
            .diorama_startup_save(&codec::diorama_scene_format(diorama_document)?)
            .map_err(diorama_refusal_convert)
    }

    fn diorama_scene_save(
        &self,
        diorama_document: &DioramaDocument,
        diorama_import_flag: bool,
    ) -> Result<String, DioramaStoreRefusal> {
        cadroue_domain::diorama::DioramaEntrance::diorama_name_check(
            &diorama_document.diorama_name,
        )?;
        if !diorama_import_flag {
            cadroue_domain::diorama::DioramaEntrance::diorama_scene_check(diorama_document)?;
        }
        let diorama_content = codec::diorama_scene_format(diorama_document)?;
        self.diorama_entrance_world
            .diorama_entry_save(
                &diorama_document.diorama_name,
                &diorama_content,
                diorama_import_flag,
            )
            .map_err(diorama_refusal_convert)
    }

    fn diorama_scene_delete(&self, diorama_name: &str) -> Result<bool, DioramaStoreRefusal> {
        cadroue_domain::diorama::DioramaEntrance::diorama_name_check(diorama_name)?;
        self.diorama_entrance_world
            .diorama_entry_delete(diorama_name)
            .map_err(diorama_refusal_convert)
    }

    fn diorama_file_export(
        &self,
        diorama_path: &str,
        diorama_document: &DioramaDocument,
    ) -> Result<(), DioramaStoreRefusal> {
        cadroue_domain::diorama::DioramaEntrance::diorama_name_check(diorama_path)?;
        cadroue_domain::diorama::DioramaEntrance::diorama_scene_check(diorama_document)?;
        let diorama_content = codec::diorama_scene_format(diorama_document)?;
        self.diorama_entrance_world
            .diorama_file_export(diorama_path, &diorama_content)
            .map_err(diorama_refusal_convert)
    }

    fn diorama_file_import(
        &self,
        diorama_path: &str,
        diorama_stem: &str,
        diorama_fallback: &str,
    ) -> Result<DioramaDocument, DioramaStoreRefusal> {
        cadroue_domain::diorama::DioramaEntrance::diorama_name_check(diorama_path)?;
        let diorama_content = self
            .diorama_entrance_world
            .diorama_file_import(diorama_path)
            .map_err(diorama_refusal_convert)?;
        let mut diorama_document = diorama_scene_parse(&diorama_content)?;
        if diorama_document.diorama_name.trim().is_empty() {
            diorama_document.diorama_name = if !diorama_stem.trim().is_empty() {
                String::from(diorama_stem.trim())
            } else {
                String::from(diorama_fallback.trim())
            };
        }
        Ok(diorama_document)
    }
}

fn diorama_scene_parse(diorama_content: &str) -> Result<DioramaDocument, DioramaStoreRefusal> {
    let diorama_document = codec::diorama_scene_parse(diorama_content)?;
    cadroue_domain::diorama::DioramaEntrance::diorama_scene_check(&diorama_document)
        .map_err(|_| DioramaStoreRefusal::DioramaCorruptRefusal)?;
    Ok(diorama_document)
}

fn diorama_status_convert(diorama_state: DioramaState) -> DioramaStatus {
    match diorama_state {
        DioramaState::DioramaStatePresence => DioramaStatus::DioramaLoadedStatus,
        DioramaState::DioramaStateAbsence => DioramaStatus::DioramaMissingStatus,
    }
}

fn diorama_refusal_convert(diorama_refusal: DioramaFileRefusal) -> DioramaStoreRefusal {
    match diorama_refusal {
        DioramaFileRefusal::DioramaFileCorruption => DioramaStoreRefusal::DioramaCorruptRefusal,
        DioramaFileRefusal::DioramaFileInput(diorama_detail) => {
            DioramaStoreRefusal::DioramaReadRefusal(diorama_detail)
        }
        DioramaFileRefusal::DioramaFileOutput(diorama_detail) => {
            DioramaStoreRefusal::DioramaWriteRefusal(diorama_detail)
        }
    }
}
