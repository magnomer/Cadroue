pub mod contract;

use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

use crate::nomenclator::NomenclatorEntrance;
use crate::nomenclator::contract::NomenclatorContract as _;
use crate::preset::contract::{
    PresetCollisionPolicy, PresetContract, PresetCopyRefusal, PresetDocument,
};
use crate::waybill::WaybillEntrance;
use crate::waybill::contract::{WaybillContract as _, WaybillEncoding};

pub struct PresetEntrance;

impl PresetContract for PresetEntrance {
    fn preset_copy_create(
        preset_selected_name: &str,
        preset_occupant_names: &[String],
        preset_source: Option<&PresetDocument>,
    ) -> Result<Option<PresetDocument>, PresetCopyRefusal> {
        let preset_name = NomenclatorEntrance::nomenclator_label_claim(
            preset_selected_name,
            preset_occupant_names,
            ' ',
        )
        .map_err(|_| PresetCopyRefusal)?;
        Ok(preset_source.cloned().map(|mut preset_document| {
            preset_document.preset_name = preset_name;
            preset_document.preset_group = None;
            preset_document
        }))
    }

    fn preset_encoding_read(preset_document: &PresetDocument) -> WaybillEncoding {
        let preset_folder = WaybillEntrance::waybill_folder_select(
            &preset_document.preset_encoding.waybill_encoding_location,
            &preset_document.preset_folders,
        );
        let preset_suffix = match Self::preset_policy_read(
            &preset_document.preset_encoding.waybill_encoding_collision,
        ) {
            PresetCollisionPolicy::PresetCollisionOutput => {
                preset_document.preset_output_suffix.as_str()
            }
            PresetCollisionPolicy::PresetCollisionSource => {
                preset_document.preset_source_suffix.as_str()
            }
            PresetCollisionPolicy::PresetCollisionReplacement => "",
        };
        let mut preset_encoding = preset_document.preset_encoding.clone();
        preset_encoding.waybill_encoding_folder = preset_folder;
        preset_encoding.waybill_encoding_profile = preset_document.preset_name.clone();
        preset_encoding.waybill_encoding_suffix = String::from(preset_suffix);
        preset_encoding
    }

    fn preset_policy_read(preset_collision_word: &str) -> PresetCollisionPolicy {
        match preset_collision_word.trim() {
            "Rename output" => PresetCollisionPolicy::PresetCollisionOutput,
            "Rename existing" => PresetCollisionPolicy::PresetCollisionSource,
            _ => PresetCollisionPolicy::PresetCollisionReplacement,
        }
    }

    fn preset_keys_check(preset_documents: &[PresetDocument]) -> bool {
        let mut preset_keys = BTreeSet::new();
        preset_documents.iter().all(|preset_document| {
            let preset_key = preset_key_create(preset_document);
            !preset_key.is_empty() && preset_keys.insert(preset_key)
        })
    }

    fn preset_occupant_check(preset_occupants: &[String], preset_candidate: &str) -> bool {
        let preset_key_value = preset_candidate.trim().to_lowercase();
        preset_occupants
            .iter()
            .any(|preset_occupant| preset_occupant.trim().to_lowercase() == preset_key_value)
    }

    fn preset_merge_create(
        preset_baseline: &[PresetDocument],
        preset_local_documents: &[PresetDocument],
        preset_stored_documents: &[PresetDocument],
    ) -> Vec<PresetDocument> {
        let preset_baseline_map = preset_lookup_create(preset_baseline);
        let preset_stored_map = preset_lookup_create(preset_stored_documents);
        let mut preset_merged_list = Vec::new();
        let mut preset_taken_names = BTreeSet::new();

        for preset_document in preset_local_documents {
            let preset_key = preset_key_create(preset_document);
            let preset_choice =
                if preset_baseline_map.get(&preset_key).copied() == Some(preset_document) {
                    preset_stored_map.get(&preset_key).copied()
                } else {
                    Some(preset_document)
                };
            if let Some(preset_entry) = preset_choice {
                preset_merged_list.push(preset_entry.clone());
                preset_taken_names.insert(preset_key);
            }
        }

        for preset_document in preset_stored_documents {
            let preset_key = preset_key_create(preset_document);
            if !preset_taken_names.contains(&preset_key)
                && !preset_baseline_map.contains_key(&preset_key)
            {
                preset_merged_list.push(preset_document.clone());
            }
        }

        preset_merged_list
    }
}

fn preset_key_create(preset_document: &PresetDocument) -> String {
    preset_document.preset_name.trim().to_lowercase()
}

fn preset_lookup_create(preset_documents: &[PresetDocument]) -> BTreeMap<String, &PresetDocument> {
    preset_documents
        .iter()
        .map(|preset_document| (preset_key_create(preset_document), preset_document))
        .collect()
}
