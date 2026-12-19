pub mod contract;
mod conversion;
mod inspector;
mod retention;

use alloc::{string::String, sync::Arc, vec::Vec};

use cadroue_domain::supply::DomainSupply;

use self::contract::{DioramaContract, DioramaDocument, DioramaStatus, DioramaStoreRefusal};

#[derive(Clone)]
pub struct DioramaEntrance {
    diorama_entrance_supply: Arc<DomainSupply>,
}

impl DioramaEntrance {
    pub(crate) fn diorama_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        DioramaEntrance {
            diorama_entrance_supply: domain_supply,
        }
    }
}

impl DioramaContract for DioramaEntrance {
    fn diorama_catalogue_load(
        &self,
    ) -> Result<(DioramaStatus, Vec<DioramaDocument>), DioramaStoreRefusal> {
        self.diorama_entrance_supply
            .diorama_store_port
            .diorama_catalogue_load()
            .map(|(diorama_status, diorama_entries)| {
                let diorama_list = diorama_entries
                    .into_iter()
                    .map(conversion::diorama_scene_build)
                    .collect();
                (
                    conversion::diorama_status_convert(diorama_status),
                    diorama_list,
                )
            })
            .map_err(conversion::diorama_refusal_convert)
    }

    fn diorama_startup_load(&self) -> Result<Option<DioramaDocument>, DioramaStoreRefusal> {
        self.diorama_entrance_supply
            .diorama_store_port
            .diorama_startup_load()
            .map(|diorama_document| diorama_document.map(conversion::diorama_scene_build))
            .map_err(conversion::diorama_refusal_convert)
    }

    fn diorama_startup_save(
        &self,
        diorama_document: &DioramaDocument,
    ) -> Result<(), DioramaStoreRefusal> {
        self.diorama_entrance_supply
            .diorama_store_port
            .diorama_startup_save(&conversion::diorama_scene_convert(diorama_document))
            .map_err(conversion::diorama_refusal_convert)
    }

    fn diorama_scene_save(
        &self,
        diorama_document: &DioramaDocument,
        diorama_import_flag: bool,
    ) -> Result<String, DioramaStoreRefusal> {
        let domain_document = conversion::diorama_scene_convert(diorama_document);
        self.diorama_entrance_supply
            .diorama_store_port
            .diorama_scene_save(&domain_document, diorama_import_flag)
            .map_err(conversion::diorama_refusal_convert)
    }

    fn diorama_scene_delete(&self, diorama_name: &str) -> Result<bool, DioramaStoreRefusal> {
        self.diorama_entrance_supply
            .diorama_store_port
            .diorama_scene_delete(diorama_name)
            .map_err(conversion::diorama_refusal_convert)
    }

    fn diorama_file_export(
        &self,
        diorama_path: &str,
        diorama_document: &DioramaDocument,
    ) -> Result<(), DioramaStoreRefusal> {
        let domain_document = conversion::diorama_scene_convert(diorama_document);
        self.diorama_entrance_supply
            .diorama_store_port
            .diorama_file_export(diorama_path, &domain_document)
            .map_err(conversion::diorama_refusal_convert)
    }

    fn diorama_file_import(
        &self,
        diorama_path: &str,
        diorama_stem: &str,
        diorama_fallback: &str,
    ) -> Result<DioramaDocument, DioramaStoreRefusal> {
        self.diorama_entrance_supply
            .diorama_store_port
            .diorama_file_import(diorama_path, diorama_stem, diorama_fallback)
            .map(conversion::diorama_scene_build)
            .map_err(conversion::diorama_refusal_convert)
    }
}
