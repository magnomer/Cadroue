use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiaryWorldExit {
    pub diary_exit_code: i32,
    pub diary_exit_key: String,
    pub diary_exit_symbol: Option<String>,
    pub diary_exit_visibility: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiaryWorldEntry {
    pub diary_entry_sequence: u64,
    pub diary_entry_time: u64,
    pub diary_entry_kind: u8,
    pub diary_entry_summary: String,
    pub diary_entry_detail: Option<String>,
    pub diary_entry_span: Option<f64>,
    pub diary_entry_exit: Option<DiaryWorldExit>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiaryWorldFile {
    pub diary_file_name: String,
    pub diary_file_path: String,
    pub diary_file_size: u64,
    pub diary_file_time: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DiaryFileRefusal {
    DiaryFilePath,
    DiaryFileInput(String),
    DiaryFileOutput(String),
}

pub trait DiaryWorldPort: Send + Sync {
    fn diary_entry_add(
        &self,
        diary_entry: DiaryWorldEntry,
        diary_capacity: usize,
    ) -> DiaryWorldEntry;

    fn diary_line_append(&self, diary_line: &str) -> Result<(), DiaryFileRefusal>;

    fn diary_entries_read(
        &self,
        diary_since_sequence: u64,
        diary_max_count: usize,
    ) -> Vec<DiaryWorldEntry>;

    fn diary_files_read(&self) -> Result<Vec<DiaryWorldFile>, DiaryFileRefusal>;

    fn diary_file_read(&self, diary_path: &str) -> Result<String, DiaryFileRefusal>;

    fn diary_folder_read(&self) -> String;

    fn diary_verbosity_read(&self) -> bool;

    fn diary_verbosity_set(&self, diary_verbose_flag: bool);
}

pub trait DiaryContract: Sized {
    fn diary_entrance_create(diary_world: Arc<dyn DiaryWorldPort>) -> Self;
}
