use alloc::{string::String, sync::Arc};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PresetFileRefusal {
    PresetFileFailure(String),
    PresetFileBlockage,
    PresetFileAbsence,
    PresetFileMalformation,
}

pub trait PresetFilePort: Send + Sync {
    fn preset_path_read(&self, preset_store_name: &str) -> Result<String, PresetFileRefusal>;

    fn preset_native_read(&self) -> &'static [(&'static str, &'static str)];

    fn preset_collection_read(
        &self,
        preset_path: &str,
    ) -> Result<Option<String>, PresetFileRefusal>;

    fn preset_collection_update(
        &self,
        preset_path: &str,
        preset_operation: &mut dyn FnMut(Option<String>) -> Option<String>,
    ) -> Result<(), PresetFileRefusal>;

    fn preset_file_read(&self, preset_path: &str) -> Result<String, PresetFileRefusal>;

    fn preset_file_write(
        &self,
        preset_path: &str,
        preset_content: &str,
        preset_store_path: &str,
    ) -> Result<(), PresetFileRefusal>;
}

pub trait PresetContract: Sized {
    fn preset_entrance_create(preset_file: Arc<dyn PresetFilePort>) -> Self;
}
