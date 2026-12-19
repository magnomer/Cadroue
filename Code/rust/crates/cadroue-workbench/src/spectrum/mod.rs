pub mod contract;

use alloc::string::String;
use alloc::vec::Vec;

use cadroue_application::spectrum::contract::{
    SpectrumCollection as SpectrumUnitCollection, SpectrumContract as SpectrumUnit,
    SpectrumEntry as SpectrumUnitEntry, SpectrumRefusal as SpectrumUnitRefusal,
};

use crate::spectrum::contract::{
    SpectrumCollection, SpectrumContract, SpectrumEntry, SpectrumRefusal,
};

pub struct SpectrumSession {
    spectrum_unit: cadroue_application::spectrum::SpectrumEntrance,
}

pub struct SpectrumEntrance;

impl SpectrumContract for SpectrumEntrance {
    fn spectrum_create(
        &self,
        spectrum_unit: cadroue_application::spectrum::SpectrumEntrance,
    ) -> SpectrumSession {
        SpectrumSession { spectrum_unit }
    }

    fn spectrum_collection_read(
        &self,
        spectrum_session: &SpectrumSession,
    ) -> Result<SpectrumCollection, SpectrumRefusal> {
        SpectrumUnit::spectrum_collection_read(&spectrum_session.spectrum_unit)
            .map(spectrum_collection_convert)
            .map_err(spectrum_refusal_convert)
    }

    fn spectrum_colors_read(
        &self,
        spectrum_session: &SpectrumSession,
        spectrum_key: &str,
    ) -> Result<Vec<String>, SpectrumRefusal> {
        SpectrumUnit::spectrum_colors_read(&spectrum_session.spectrum_unit, spectrum_key)
            .map_err(spectrum_refusal_convert)
    }

    fn spectrum_file_import(
        &self,
        spectrum_session: &SpectrumSession,
        spectrum_source: &str,
    ) -> Result<String, SpectrumRefusal> {
        SpectrumUnit::spectrum_file_import(&spectrum_session.spectrum_unit, spectrum_source)
            .map_err(spectrum_refusal_convert)
    }

    fn spectrum_file_export(
        &self,
        spectrum_session: &SpectrumSession,
        spectrum_key: &str,
        spectrum_target: &str,
    ) -> Result<(), SpectrumRefusal> {
        SpectrumUnit::spectrum_file_export(
            &spectrum_session.spectrum_unit,
            spectrum_key,
            spectrum_target,
        )
        .map_err(spectrum_refusal_convert)
    }

    fn spectrum_entry_remove(
        &self,
        spectrum_session: &SpectrumSession,
        spectrum_key: &str,
    ) -> Result<(), SpectrumRefusal> {
        SpectrumUnit::spectrum_entry_remove(&spectrum_session.spectrum_unit, spectrum_key)
            .map_err(spectrum_refusal_convert)
    }
}

fn spectrum_collection_convert(spectrum_collection: SpectrumUnitCollection) -> SpectrumCollection {
    SpectrumCollection {
        spectrum_collection_folder: spectrum_collection.spectrum_collection_folder,
        spectrum_collection_entries: spectrum_collection
            .spectrum_collection_entries
            .into_iter()
            .map(spectrum_entry_convert)
            .collect(),
    }
}

fn spectrum_entry_convert(spectrum_entry: SpectrumUnitEntry) -> SpectrumEntry {
    SpectrumEntry {
        spectrum_entry_key: spectrum_entry.spectrum_entry_key,
        spectrum_stock_flag: spectrum_entry.spectrum_stock_flag,
        spectrum_removable_flag: spectrum_entry.spectrum_removable_flag,
        spectrum_entry_colors: spectrum_entry.spectrum_entry_colors,
    }
}

fn spectrum_refusal_convert(spectrum_refusal: SpectrumUnitRefusal) -> SpectrumRefusal {
    match spectrum_refusal {
        SpectrumUnitRefusal::SpectrumRefusalValidity => SpectrumRefusal::SpectrumRefusalValidity,
        SpectrumUnitRefusal::SpectrumRefusalReservation => {
            SpectrumRefusal::SpectrumRefusalReservation
        }
        SpectrumUnitRefusal::SpectrumRefusalAbsence => SpectrumRefusal::SpectrumRefusalAbsence,
        SpectrumUnitRefusal::SpectrumRefusalStorage(spectrum_detail) => {
            SpectrumRefusal::SpectrumRefusalStorage(spectrum_detail)
        }
    }
}
