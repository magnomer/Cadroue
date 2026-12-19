pub mod contract;

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use cadroue_domain::spectrum::SpectrumEntrance as DomainSpectrum;
use cadroue_domain::spectrum::contract::{
    SpectrumCollection as DomainCollection, SpectrumContract as _, SpectrumEntry as DomainEntry,
    SpectrumRefusal as DomainRefusal,
};
use cadroue_domain::supply::DomainSupply;

use crate::spectrum::contract::{
    SpectrumCollection, SpectrumContract, SpectrumEntry, SpectrumRefusal,
};

#[derive(Clone)]
pub struct SpectrumEntrance {
    spectrum_entrance_supply: Arc<DomainSupply>,
}

impl SpectrumEntrance {
    pub(crate) fn spectrum_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        Self {
            spectrum_entrance_supply: domain_supply,
        }
    }
}

impl SpectrumContract for SpectrumEntrance {
    fn spectrum_collection_read(&self) -> Result<SpectrumCollection, SpectrumRefusal> {
        let spectrum_state = self
            .spectrum_entrance_supply
            .spectrum_store_port
            .spectrum_state_read()
            .map_err(spectrum_refusal_convert)?;
        let spectrum_collection = DomainSpectrum::spectrum_collection_build(spectrum_state);
        Ok(spectrum_collection_convert(spectrum_collection))
    }

    fn spectrum_colors_read(&self, spectrum_key: &str) -> Result<Vec<String>, SpectrumRefusal> {
        let spectrum_state = self
            .spectrum_entrance_supply
            .spectrum_store_port
            .spectrum_state_read()
            .map_err(spectrum_refusal_convert)?;
        let spectrum_collection = DomainSpectrum::spectrum_collection_build(spectrum_state);
        Ok(DomainSpectrum::spectrum_colors_resolve(
            &spectrum_collection,
            spectrum_key,
        ))
    }

    fn spectrum_file_import(&self, spectrum_source: &str) -> Result<String, SpectrumRefusal> {
        let spectrum_file = self
            .spectrum_entrance_supply
            .spectrum_store_port
            .spectrum_file_read(spectrum_source)
            .map_err(spectrum_refusal_convert)?;
        let (spectrum_name, _) = DomainSpectrum::spectrum_record_check(&spectrum_file)
            .map_err(spectrum_refusal_convert)?;
        let spectrum_file_name = DomainSpectrum::spectrum_name_build(&spectrum_name)
            .map_err(spectrum_refusal_convert)?;
        let spectrum_target = self
            .spectrum_entrance_supply
            .spectrum_store_port
            .spectrum_file_import(spectrum_source, &spectrum_file_name)
            .map_err(spectrum_refusal_convert)?;

        let spectrum_state = self
            .spectrum_entrance_supply
            .spectrum_store_port
            .spectrum_state_read()
            .map_err(spectrum_refusal_convert)?;
        let spectrum_collection = DomainSpectrum::spectrum_collection_build(spectrum_state);
        let spectrum_key = spectrum_collection
            .spectrum_collection_entries
            .into_iter()
            .find(|spectrum_entry| {
                spectrum_entry
                    .spectrum_entry_path
                    .as_deref()
                    .is_some_and(|spectrum_path| {
                        spectrum_path.eq_ignore_ascii_case(&spectrum_target)
                    })
            })
            .map(|spectrum_entry| spectrum_entry.spectrum_entry_key)
            .unwrap_or(spectrum_name);
        Ok(spectrum_key)
    }

    fn spectrum_file_export(
        &self,
        spectrum_key: &str,
        spectrum_target: &str,
    ) -> Result<(), SpectrumRefusal> {
        let spectrum_state = self
            .spectrum_entrance_supply
            .spectrum_store_port
            .spectrum_state_read()
            .map_err(spectrum_refusal_convert)?;
        let spectrum_collection = DomainSpectrum::spectrum_collection_build(spectrum_state);
        let spectrum_entry = spectrum_collection
            .spectrum_collection_entries
            .iter()
            .find(|spectrum_entry| spectrum_entry.spectrum_entry_key == spectrum_key)
            .ok_or(SpectrumRefusal::SpectrumRefusalAbsence)?;
        self.spectrum_entrance_supply
            .spectrum_store_port
            .spectrum_file_save(
                spectrum_target,
                &spectrum_entry.spectrum_entry_key,
                &spectrum_entry.spectrum_entry_colors,
            )
            .map_err(spectrum_refusal_convert)
    }

    fn spectrum_entry_remove(&self, spectrum_key: &str) -> Result<(), SpectrumRefusal> {
        if spectrum_key == DomainSpectrum::spectrum_default_read() {
            return Err(SpectrumRefusal::SpectrumRefusalReservation);
        }
        let spectrum_state = self
            .spectrum_entrance_supply
            .spectrum_store_port
            .spectrum_state_read()
            .map_err(spectrum_refusal_convert)?;
        let spectrum_hidden_list = spectrum_state.spectrum_hidden_list.clone();
        let spectrum_collection = DomainSpectrum::spectrum_collection_build(spectrum_state);
        let spectrum_entry = spectrum_collection
            .spectrum_collection_entries
            .into_iter()
            .find(|spectrum_entry| spectrum_entry.spectrum_entry_key == spectrum_key)
            .ok_or(SpectrumRefusal::SpectrumRefusalAbsence)?;
        if spectrum_entry.spectrum_stock_flag {
            let spectrum_updated_list =
                DomainSpectrum::spectrum_hidden_add(&spectrum_hidden_list, spectrum_key)
                    .map_err(spectrum_refusal_convert)?;
            return self
                .spectrum_entrance_supply
                .spectrum_store_port
                .spectrum_hidden_save(&spectrum_updated_list)
                .map_err(spectrum_refusal_convert);
        }
        let Some(spectrum_path) = spectrum_entry.spectrum_entry_path else {
            return Err(SpectrumRefusal::SpectrumRefusalAbsence);
        };
        self.spectrum_entrance_supply
            .spectrum_store_port
            .spectrum_file_remove(&spectrum_path)
            .map_err(spectrum_refusal_convert)
    }
}

fn spectrum_collection_convert(spectrum_collection: DomainCollection) -> SpectrumCollection {
    SpectrumCollection {
        spectrum_collection_folder: spectrum_collection.spectrum_collection_folder,
        spectrum_collection_entries: spectrum_collection
            .spectrum_collection_entries
            .into_iter()
            .map(spectrum_entry_convert)
            .collect(),
    }
}

fn spectrum_entry_convert(spectrum_entry: DomainEntry) -> SpectrumEntry {
    SpectrumEntry {
        spectrum_entry_key: spectrum_entry.spectrum_entry_key,
        spectrum_stock_flag: spectrum_entry.spectrum_stock_flag,
        spectrum_removable_flag: spectrum_entry.spectrum_removable_flag,
        spectrum_entry_colors: spectrum_entry.spectrum_entry_colors,
    }
}

fn spectrum_refusal_convert(spectrum_refusal: DomainRefusal) -> SpectrumRefusal {
    match spectrum_refusal {
        DomainRefusal::SpectrumRefusalValidity => SpectrumRefusal::SpectrumRefusalValidity,
        DomainRefusal::SpectrumRefusalReservation => SpectrumRefusal::SpectrumRefusalReservation,
        DomainRefusal::SpectrumRefusalAbsence => SpectrumRefusal::SpectrumRefusalAbsence,
        DomainRefusal::SpectrumRefusalStorage(spectrum_detail) => {
            SpectrumRefusal::SpectrumRefusalStorage(spectrum_detail)
        }
    }
}
