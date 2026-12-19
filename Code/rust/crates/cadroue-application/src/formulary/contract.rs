use alloc::{string::String, vec::Vec};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FormularyRefusal {
    FormularyRefusalPort(String),
    FormularyRefusalMalformation,
    FormularyRefusalBlockage,
    FormularyRefusalName,
    FormularyRefusalEmptiness,
    FormularyRefusalCollision,
    FormularyRefusalAbsence,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FormularyRule {
    pub formulary_rule_inclusion: bool,
    pub formulary_rule_entirety: bool,
    pub formulary_rule_exclusion: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FormularyFolder {
    pub formulary_folder_subfolder: String,
    pub formulary_folder_sibling: String,
    pub formulary_folder_custom: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FormularyStream {
    pub formulary_stream_selection: String,
    pub formulary_stream_mode: String,
    pub formulary_stream_encoder: String,
    pub formulary_stream_rate: String,
    pub formulary_stream_quality: String,
    pub formulary_stream_speed: String,
    pub formulary_stream_option: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FormularyVideo {
    pub formulary_video_stream: FormularyStream,
    pub formulary_video_size: String,
    pub formulary_video_reactivity: bool,
    pub formulary_video_framerate: String,
    pub formulary_video_pixel: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FormularyAudio {
    pub formulary_audio_stream: FormularyStream,
    pub formulary_audio_sample: String,
    pub formulary_audio_channel: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FormularyEncoding {
    pub formulary_encoding_pattern: String,
    pub formulary_encoding_container: String,
    pub formulary_encoding_extension: String,
    pub formulary_encoding_location: String,
    pub formulary_encoding_folder: String,
    pub formulary_encoding_video: FormularyVideo,
    pub formulary_encoding_audio: FormularyAudio,
    pub formulary_encoding_profile: String,
    pub formulary_encoding_collision: String,
    pub formulary_encoding_suffix: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FormularyEntry {
    pub formulary_entry_name: String,
    pub formulary_entry_group: Option<String>,
    pub formulary_entry_encoding: FormularyEncoding,
    pub formulary_entry_folder: FormularyFolder,
    pub formulary_output_suffix: String,
    pub formulary_source_suffix: String,
}

pub trait FormularyContract {
    fn formulary_rule_read(&self, formulary_selection: &str, formulary_mode: &str)
    -> FormularyRule;

    fn formulary_path_resolve(&self) -> Result<String, FormularyRefusal>;

    fn formulary_default_read(&self) -> Vec<FormularyEntry>;

    fn formulary_collection_load(
        &self,
        formulary_store_path: &str,
    ) -> Result<Vec<FormularyEntry>, FormularyRefusal>;

    fn formulary_collection_save(
        &self,
        formulary_store_path: &str,
        formulary_baseline: &[FormularyEntry],
        formulary_local_documents: &[FormularyEntry],
    ) -> Result<Vec<FormularyEntry>, FormularyRefusal>;

    fn formulary_preset_import(
        &self,
        formulary_path: &str,
        formulary_occupants: &[String],
    ) -> Result<FormularyEntry, FormularyRefusal>;

    fn formulary_preset_export(
        &self,
        formulary_path: &str,
        formulary_entry: &FormularyEntry,
    ) -> Result<(), FormularyRefusal>;

    fn formulary_copy_create(
        &self,
        formulary_selected_name: &str,
        formulary_occupants: &[String],
        formulary_source: Option<&FormularyEntry>,
    ) -> Result<Option<FormularyEntry>, FormularyRefusal>;
}
