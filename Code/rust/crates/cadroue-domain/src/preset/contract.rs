use alloc::{string::String, vec::Vec};

use crate::waybill::contract::{WaybillEncoding, WaybillFolderSelection};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PresetDocument {
    pub preset_name: String,
    pub preset_group: Option<String>,
    pub preset_encoding: WaybillEncoding,
    pub preset_folders: WaybillFolderSelection,
    pub preset_output_suffix: String,
    pub preset_source_suffix: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PresetCopyRefusal;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PresetCollisionPolicy {
    PresetCollisionReplacement,
    PresetCollisionOutput,
    PresetCollisionSource,
}

pub trait PresetContract {
    fn preset_copy_create(
        preset_selected_name: &str,
        preset_occupant_names: &[String],
        preset_source: Option<&PresetDocument>,
    ) -> Result<Option<PresetDocument>, PresetCopyRefusal>;

    fn preset_encoding_read(preset_document: &PresetDocument) -> WaybillEncoding;

    fn preset_policy_read(preset_collision_word: &str) -> PresetCollisionPolicy;

    fn preset_keys_check(preset_documents: &[PresetDocument]) -> bool;

    fn preset_occupant_check(preset_occupants: &[String], preset_candidate: &str) -> bool;

    fn preset_merge_create(
        preset_baseline: &[PresetDocument],
        preset_local_documents: &[PresetDocument],
        preset_stored_documents: &[PresetDocument],
    ) -> Vec<PresetDocument>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PresetStoreRefusal {
    PresetRefusalPort(String),
    PresetRefusalMalformation,
    PresetRefusalBlockage,
    PresetRefusalAbsence,
}

pub trait PresetStorePort: Send + Sync {
    fn preset_path_resolve(&self) -> Result<String, PresetStoreRefusal>;

    fn preset_native_load(&self) -> Result<Vec<PresetDocument>, PresetStoreRefusal>;

    fn preset_collection_load(
        &self,
        preset_store_path: &str,
    ) -> Result<Vec<PresetDocument>, PresetStoreRefusal>;

    fn preset_collection_save(
        &self,
        preset_store_path: &str,
        preset_operation: &mut dyn FnMut(Vec<PresetDocument>) -> Option<Vec<PresetDocument>>,
    ) -> Result<(), PresetStoreRefusal>;

    fn preset_entry_import(&self, preset_path: &str) -> Result<PresetDocument, PresetStoreRefusal>;

    fn preset_entry_export(
        &self,
        preset_path: &str,
        preset_document: &PresetDocument,
    ) -> Result<(), PresetStoreRefusal>;
}
