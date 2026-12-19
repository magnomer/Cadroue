use alloc::string::String;
use alloc::vec::Vec;

pub use crate::spectrum::SpectrumSession;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpectrumEntry {
    pub spectrum_entry_key: String,
    pub spectrum_stock_flag: bool,
    pub spectrum_removable_flag: bool,
    pub spectrum_entry_colors: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpectrumCollection {
    pub spectrum_collection_folder: String,
    pub spectrum_collection_entries: Vec<SpectrumEntry>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SpectrumRefusal {
    SpectrumRefusalValidity,
    SpectrumRefusalReservation,
    SpectrumRefusalAbsence,
    SpectrumRefusalStorage(String),
}

pub trait SpectrumContract {
    fn spectrum_create(
        &self,
        spectrum_unit: cadroue_application::spectrum::SpectrumEntrance,
    ) -> SpectrumSession;

    fn spectrum_collection_read(
        &self,
        spectrum_session: &SpectrumSession,
    ) -> Result<SpectrumCollection, SpectrumRefusal>;

    fn spectrum_colors_read(
        &self,
        spectrum_session: &SpectrumSession,
        spectrum_key: &str,
    ) -> Result<Vec<String>, SpectrumRefusal>;

    fn spectrum_file_import(
        &self,
        spectrum_session: &SpectrumSession,
        spectrum_source: &str,
    ) -> Result<String, SpectrumRefusal>;

    fn spectrum_file_export(
        &self,
        spectrum_session: &SpectrumSession,
        spectrum_key: &str,
        spectrum_target: &str,
    ) -> Result<(), SpectrumRefusal>;

    fn spectrum_entry_remove(
        &self,
        spectrum_session: &SpectrumSession,
        spectrum_key: &str,
    ) -> Result<(), SpectrumRefusal>;
}
