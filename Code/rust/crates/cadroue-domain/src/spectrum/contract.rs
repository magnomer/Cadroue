use alloc::string::String;
use alloc::vec::Vec;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpectrumEntry {
    pub spectrum_entry_key: String,
    pub spectrum_stock_flag: bool,
    pub spectrum_removable_flag: bool,
    pub spectrum_entry_colors: Vec<String>,
    pub spectrum_entry_path: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpectrumCollection {
    pub spectrum_collection_folder: String,
    pub spectrum_collection_entries: Vec<SpectrumEntry>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpectrumFileData {
    pub spectrum_file_name: String,
    pub spectrum_file_colors: Vec<String>,
    pub spectrum_file_path: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpectrumDiskState {
    pub spectrum_state_folder: String,
    pub spectrum_hidden_list: Vec<String>,
    pub spectrum_file_data: Vec<SpectrumFileData>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SpectrumRefusal {
    SpectrumRefusalValidity,
    SpectrumRefusalReservation,
    SpectrumRefusalAbsence,
    SpectrumRefusalStorage(String),
}

pub trait SpectrumStorePort: Send + Sync {
    fn spectrum_state_read(&self) -> Result<SpectrumDiskState, SpectrumRefusal>;

    fn spectrum_file_read(&self, spectrum_path: &str) -> Result<SpectrumFileData, SpectrumRefusal>;

    fn spectrum_file_import(
        &self,
        spectrum_source: &str,
        spectrum_file_name: &str,
    ) -> Result<String, SpectrumRefusal>;

    fn spectrum_file_save(
        &self,
        spectrum_target: &str,
        spectrum_name: &str,
        spectrum_colors: &[String],
    ) -> Result<(), SpectrumRefusal>;

    fn spectrum_hidden_save(&self, spectrum_hidden_list: &[String]) -> Result<(), SpectrumRefusal>;

    fn spectrum_file_remove(&self, spectrum_path: &str) -> Result<(), SpectrumRefusal>;
}

pub trait SpectrumContract {
    fn spectrum_default_read() -> &'static str;

    fn spectrum_stock_check(spectrum_key: &str) -> bool;

    fn spectrum_hex_normalize(spectrum_value: &str) -> Option<String>;

    fn spectrum_record_check(
        spectrum_file: &SpectrumFileData,
    ) -> Result<(String, Vec<String>), SpectrumRefusal>;

    fn spectrum_name_build(spectrum_name: &str) -> Result<String, SpectrumRefusal>;

    fn spectrum_collection_build(spectrum_state: SpectrumDiskState) -> SpectrumCollection;

    fn spectrum_colors_resolve(
        spectrum_collection: &SpectrumCollection,
        spectrum_key: &str,
    ) -> Vec<String>;

    fn spectrum_hidden_add(
        spectrum_hidden_list: &[String],
        spectrum_key: &str,
    ) -> Result<Vec<String>, SpectrumRefusal>;
}
