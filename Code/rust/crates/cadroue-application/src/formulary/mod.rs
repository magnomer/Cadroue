pub mod contract;
mod conversion;

use alloc::{string::String, sync::Arc, vec::Vec};

use cadroue_domain::outfitter::OutfitterEntrance;
use cadroue_domain::outfitter::contract::{
    OutfitterContract as _, OutfitterInclusion, OutfitterMode,
};
use cadroue_domain::preset::PresetEntrance;
use cadroue_domain::preset::contract::{PresetContract as _, PresetDocument, PresetStoreRefusal};
use cadroue_domain::supply::DomainSupply;

use self::contract::{FormularyContract, FormularyEntry, FormularyRefusal, FormularyRule};

#[derive(Clone)]
pub struct FormularyEntrance {
    formulary_supply: Arc<DomainSupply>,
}

impl FormularyEntrance {
    pub(crate) fn formulary_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        Self {
            formulary_supply: domain_supply,
        }
    }
}

impl FormularyContract for FormularyEntrance {
    fn formulary_rule_read(
        &self,
        formulary_selection: &str,
        formulary_mode: &str,
    ) -> FormularyRule {
        FormularyRule {
            formulary_rule_inclusion: OutfitterEntrance::outfitter_inclusion_read(
                formulary_selection,
            ) == OutfitterInclusion::OutfitterInclusionPresence,
            formulary_rule_entirety: OutfitterEntrance::outfitter_selection_read(
                formulary_selection,
            ),
            formulary_rule_exclusion: OutfitterEntrance::outfitter_mode_read(formulary_mode)
                == OutfitterMode::OutfitterModeExclusion,
        }
    }

    fn formulary_path_resolve(&self) -> Result<String, FormularyRefusal> {
        self.formulary_supply
            .preset_store_port
            .preset_path_resolve()
            .map_err(formulary_refusal_resolve)
    }

    fn formulary_default_read(&self) -> Vec<FormularyEntry> {
        self.formulary_supply
            .preset_store_port
            .preset_native_load()
            .unwrap_or_default()
            .into_iter()
            .map(conversion::formulary_entry_convert)
            .collect()
    }

    fn formulary_collection_load(
        &self,
        formulary_store_path: &str,
    ) -> Result<Vec<FormularyEntry>, FormularyRefusal> {
        let formulary_documents = self
            .formulary_supply
            .preset_store_port
            .preset_collection_load(formulary_store_path)
            .map_err(formulary_refusal_resolve)?;
        if !PresetEntrance::preset_keys_check(&formulary_documents) {
            return Err(FormularyRefusal::FormularyRefusalCollision);
        }
        Ok(formulary_documents
            .into_iter()
            .map(conversion::formulary_entry_convert)
            .collect())
    }

    fn formulary_collection_save(
        &self,
        formulary_store_path: &str,
        formulary_baseline: &[FormularyEntry],
        formulary_local_documents: &[FormularyEntry],
    ) -> Result<Vec<FormularyEntry>, FormularyRefusal> {
        let formulary_baseline_presets: Vec<PresetDocument> = formulary_baseline
            .iter()
            .map(conversion::formulary_preset_convert)
            .collect();
        let formulary_local_presets: Vec<PresetDocument> = formulary_local_documents
            .iter()
            .map(conversion::formulary_preset_convert)
            .collect();
        let mut formulary_outcome: Option<Result<Vec<PresetDocument>, FormularyRefusal>> = None;
        self.formulary_supply
            .preset_store_port
            .preset_collection_save(formulary_store_path, &mut |formulary_stored_documents| {
                if !PresetEntrance::preset_keys_check(&formulary_stored_documents) {
                    formulary_outcome = Some(Err(FormularyRefusal::FormularyRefusalCollision));
                    return None;
                }
                let formulary_merged_documents = PresetEntrance::preset_merge_create(
                    &formulary_baseline_presets,
                    &formulary_local_presets,
                    &formulary_stored_documents,
                );
                formulary_outcome = Some(Ok(formulary_merged_documents.clone()));
                Some(formulary_merged_documents)
            })
            .map_err(formulary_refusal_resolve)?;
        match formulary_outcome {
            Some(Ok(formulary_merged_documents)) => Ok(formulary_merged_documents
                .into_iter()
                .map(conversion::formulary_entry_convert)
                .collect()),
            Some(Err(formulary_refusal)) => Err(formulary_refusal),
            None => Err(FormularyRefusal::FormularyRefusalPort(String::from(
                "preset collection save did not run",
            ))),
        }
    }

    fn formulary_preset_import(
        &self,
        formulary_path: &str,
        formulary_occupants: &[String],
    ) -> Result<FormularyEntry, FormularyRefusal> {
        let formulary_trimmed_path = formulary_path.trim();
        if formulary_trimmed_path.is_empty() {
            return Err(FormularyRefusal::FormularyRefusalEmptiness);
        }
        let mut formulary_document = self
            .formulary_supply
            .preset_store_port
            .preset_entry_import(formulary_trimmed_path)
            .map_err(formulary_refusal_resolve)?;
        let formulary_name =
            formulary_name_resolve(&formulary_document.preset_name, formulary_trimmed_path);
        if formulary_name.is_empty() {
            return Err(FormularyRefusal::FormularyRefusalEmptiness);
        }
        if PresetEntrance::preset_occupant_check(formulary_occupants, &formulary_name) {
            return Err(FormularyRefusal::FormularyRefusalCollision);
        }
        formulary_document.preset_name = formulary_name;
        Ok(conversion::formulary_entry_convert(formulary_document))
    }

    fn formulary_preset_export(
        &self,
        formulary_path: &str,
        formulary_entry: &FormularyEntry,
    ) -> Result<(), FormularyRefusal> {
        let formulary_trimmed_path = formulary_path.trim();
        if formulary_trimmed_path.is_empty() {
            return Err(FormularyRefusal::FormularyRefusalEmptiness);
        }
        let formulary_document = conversion::formulary_preset_convert(formulary_entry);
        self.formulary_supply
            .preset_store_port
            .preset_entry_export(formulary_trimmed_path, &formulary_document)
            .map_err(formulary_refusal_resolve)
    }

    fn formulary_copy_create(
        &self,
        formulary_selected_name: &str,
        formulary_occupants: &[String],
        formulary_source: Option<&FormularyEntry>,
    ) -> Result<Option<FormularyEntry>, FormularyRefusal> {
        let formulary_source_entry = formulary_source.map(conversion::formulary_preset_convert);
        PresetEntrance::preset_copy_create(
            formulary_selected_name,
            formulary_occupants,
            formulary_source_entry.as_ref(),
        )
        .map(|formulary_result| formulary_result.map(conversion::formulary_entry_convert))
        .map_err(|_| FormularyRefusal::FormularyRefusalName)
    }
}

fn formulary_name_resolve(formulary_stored_name: &str, formulary_path: &str) -> String {
    let formulary_trimmed_name = formulary_stored_name.trim();
    if !formulary_trimmed_name.is_empty() {
        return String::from(formulary_trimmed_name);
    }
    let formulary_file_name = formulary_path
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(formulary_path);
    let formulary_file_stem = formulary_file_name
        .rsplit_once('.')
        .map_or(formulary_file_name, |(formulary_stem, _)| formulary_stem);
    String::from(formulary_file_stem.trim())
}

fn formulary_refusal_resolve(formulary_refusal: PresetStoreRefusal) -> FormularyRefusal {
    match formulary_refusal {
        PresetStoreRefusal::PresetRefusalPort(formulary_message) => {
            FormularyRefusal::FormularyRefusalPort(formulary_message)
        }
        PresetStoreRefusal::PresetRefusalMalformation => {
            FormularyRefusal::FormularyRefusalMalformation
        }
        PresetStoreRefusal::PresetRefusalBlockage => FormularyRefusal::FormularyRefusalBlockage,
        PresetStoreRefusal::PresetRefusalAbsence => FormularyRefusal::FormularyRefusalAbsence,
    }
}
