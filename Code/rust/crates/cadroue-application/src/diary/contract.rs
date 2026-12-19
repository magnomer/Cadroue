use alloc::string::String;
use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiaryKind {
    DiaryKindInfo,
    DiaryKindLoading,
    DiaryKindCaution,
    DiaryKindFault,
    DiaryKindInteraction,
    DiaryKindWork,
    DiaryKindUi,
    DiaryKindMedia,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiaryExit {
    pub diary_exit_code: i32,
    pub diary_exit_key: String,
    pub diary_exit_symbol: Option<String>,
    pub diary_exit_visibility: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiaryEntry {
    pub diary_entry_sequence: u64,
    pub diary_entry_time: u64,
    pub diary_entry_kind: DiaryKind,
    pub diary_entry_summary: String,
    pub diary_entry_detail: Option<String>,
    pub diary_entry_span: Option<f64>,
    pub diary_entry_exit: Option<DiaryExit>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiaryFile {
    pub diary_file_name: String,
    pub diary_file_path: String,
    pub diary_file_size: u64,
    pub diary_file_time: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DiaryRefusal {
    DiaryRefusalPath,
    DiaryReadRefusal(String),
    DiaryWriteRefusal(String),
}

pub trait DiaryContract {
    fn diary_entries_read(
        &self,
        diary_since_sequence: u64,
        diary_max_count: usize,
    ) -> Vec<DiaryEntry>;

    fn diary_files_read(&self) -> Result<Vec<DiaryFile>, DiaryRefusal>;

    fn diary_file_read(&self, diary_path: &str) -> Result<String, DiaryRefusal>;

    fn diary_folder_read(&self) -> String;

    fn diary_verbosity_read(&self) -> bool;

    fn diary_verbosity_set(&self, diary_verbose_flag: bool);
}
