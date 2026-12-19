use alloc::{string::String, sync::Arc, vec::Vec};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DioramaState {
    DioramaStatePresence,
    DioramaStateAbsence,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DioramaFileRefusal {
    DioramaFileCorruption,
    DioramaFileInput(String),
    DioramaFileOutput(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DioramaItem {
    pub diorama_item_name: String,
    pub diorama_item_content: String,
}

pub trait DioramaWorldPort: Send + Sync {
    fn diorama_catalogue_load(
        &self,
    ) -> Result<(DioramaState, Vec<DioramaItem>), DioramaFileRefusal>;

    fn diorama_startup_load(&self) -> Result<Option<String>, DioramaFileRefusal>;

    fn diorama_startup_save(&self, diorama_content: &str) -> Result<(), DioramaFileRefusal>;

    fn diorama_entry_save(
        &self,
        diorama_name: &str,
        diorama_content: &str,
        diorama_creation: bool,
    ) -> Result<String, DioramaFileRefusal>;

    fn diorama_entry_delete(&self, diorama_name: &str) -> Result<bool, DioramaFileRefusal>;

    fn diorama_file_export(
        &self,
        diorama_path: &str,
        diorama_content: &str,
    ) -> Result<(), DioramaFileRefusal>;

    fn diorama_file_import(&self, diorama_path: &str) -> Result<String, DioramaFileRefusal>;
}

pub trait DioramaContract: Sized {
    fn diorama_entrance_create(diorama_world: Arc<dyn DioramaWorldPort>) -> Self;
}
