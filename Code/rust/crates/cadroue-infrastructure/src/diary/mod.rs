pub mod contract;

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use cadroue_domain::diary::DiaryEntrance as DomainDiary;
use cadroue_domain::diary::contract::{
    DiaryContract as _, DiaryEntry, DiaryExit, DiaryFile, DiaryKind, DiaryRefusal, DiaryStorePort,
};

use crate::diary::contract::{
    DiaryContract, DiaryFileRefusal, DiaryWorldEntry, DiaryWorldExit, DiaryWorldFile,
    DiaryWorldPort,
};

pub struct DiaryEntrance {
    diary_entrance_world: Arc<dyn DiaryWorldPort>,
}

impl DiaryContract for DiaryEntrance {
    fn diary_entrance_create(diary_world: Arc<dyn DiaryWorldPort>) -> Self {
        DiaryEntrance {
            diary_entrance_world: diary_world,
        }
    }
}

impl DiaryStorePort for DiaryEntrance {
    fn diary_entry_record(
        &self,
        diary_kind: DiaryKind,
        diary_summary: &str,
        diary_detail: Option<&str>,
        diary_span: Option<f64>,
    ) {
        self.diary_fault_record(diary_kind, diary_summary, diary_detail, diary_span, None);
    }

    fn diary_fault_record(
        &self,
        diary_kind: DiaryKind,
        diary_summary: &str,
        diary_detail: Option<&str>,
        diary_span: Option<f64>,
        diary_exit: Option<DiaryExit>,
    ) {
        let diary_verbose_flag = self.diary_entrance_world.diary_verbosity_read();
        if !DomainDiary::diary_kind_check(diary_kind, diary_verbose_flag) {
            return;
        }
        let diary_draft = DiaryWorldEntry {
            diary_entry_sequence: 0,
            diary_entry_time: 0,
            diary_entry_kind: diary_kind_write(diary_kind),
            diary_entry_summary: String::from(diary_summary),
            diary_entry_detail: diary_detail.map(String::from),
            diary_entry_span: diary_span,
            diary_entry_exit: diary_exit.map(diary_exit_write),
        };
        let diary_item = self
            .diary_entrance_world
            .diary_entry_add(diary_draft, DomainDiary::diary_capacity_read());
        let diary_entry = diary_entry_convert(diary_item);
        let diary_line = DomainDiary::diary_entry_format(&diary_entry);
        let _ = self.diary_entrance_world.diary_line_append(&diary_line);
    }

    fn diary_entries_read(
        &self,
        diary_since_sequence: u64,
        diary_max_count: usize,
    ) -> Vec<DiaryEntry> {
        self.diary_entrance_world
            .diary_entries_read(diary_since_sequence, diary_max_count)
            .into_iter()
            .map(diary_entry_convert)
            .collect()
    }

    fn diary_files_read(&self) -> Result<Vec<DiaryFile>, DiaryRefusal> {
        self.diary_entrance_world
            .diary_files_read()
            .map(|diary_files| diary_files.into_iter().map(diary_file_convert).collect())
            .map_err(diary_refusal_convert)
    }

    fn diary_file_read(&self, diary_path: &str) -> Result<String, DiaryRefusal> {
        DomainDiary::diary_path_check(diary_path)?;
        self.diary_entrance_world
            .diary_file_read(diary_path)
            .map_err(diary_refusal_convert)
    }

    fn diary_folder_read(&self) -> String {
        self.diary_entrance_world.diary_folder_read()
    }

    fn diary_verbosity_read(&self) -> bool {
        self.diary_entrance_world.diary_verbosity_read()
    }

    fn diary_verbosity_set(&self, diary_verbose_flag: bool) {
        self.diary_entrance_world
            .diary_verbosity_set(diary_verbose_flag);
    }
}

fn diary_kind_write(diary_kind: DiaryKind) -> u8 {
    match diary_kind {
        DiaryKind::DiaryKindInfo => 0,
        DiaryKind::DiaryKindLoading => 1,
        DiaryKind::DiaryKindCaution => 2,
        DiaryKind::DiaryKindFault => 3,
        DiaryKind::DiaryKindInteraction => 4,
        DiaryKind::DiaryKindWork => 5,
        DiaryKind::DiaryKindUi => 6,
        DiaryKind::DiaryKindMedia => 7,
    }
}

fn diary_kind_convert(diary_kind_value: u8) -> DiaryKind {
    match diary_kind_value {
        1 => DiaryKind::DiaryKindLoading,
        2 => DiaryKind::DiaryKindCaution,
        3 => DiaryKind::DiaryKindFault,
        4 => DiaryKind::DiaryKindInteraction,
        5 => DiaryKind::DiaryKindWork,
        6 => DiaryKind::DiaryKindUi,
        7 => DiaryKind::DiaryKindMedia,
        _ => DiaryKind::DiaryKindInfo,
    }
}

fn diary_exit_write(diary_exit: DiaryExit) -> DiaryWorldExit {
    DiaryWorldExit {
        diary_exit_code: diary_exit.diary_exit_code,
        diary_exit_key: diary_exit.diary_exit_key,
        diary_exit_symbol: diary_exit.diary_exit_symbol,
        diary_exit_visibility: diary_exit.diary_exit_visibility,
    }
}

fn diary_exit_convert(diary_world_exit: DiaryWorldExit) -> DiaryExit {
    DiaryExit {
        diary_exit_code: diary_world_exit.diary_exit_code,
        diary_exit_key: diary_world_exit.diary_exit_key,
        diary_exit_symbol: diary_world_exit.diary_exit_symbol,
        diary_exit_visibility: diary_world_exit.diary_exit_visibility,
    }
}

fn diary_entry_convert(diary_world_entry: DiaryWorldEntry) -> DiaryEntry {
    DiaryEntry {
        diary_entry_sequence: diary_world_entry.diary_entry_sequence,
        diary_entry_time: diary_world_entry.diary_entry_time,
        diary_entry_kind: diary_kind_convert(diary_world_entry.diary_entry_kind),
        diary_entry_summary: diary_world_entry.diary_entry_summary,
        diary_entry_detail: diary_world_entry.diary_entry_detail,
        diary_entry_span: diary_world_entry.diary_entry_span,
        diary_entry_exit: diary_world_entry.diary_entry_exit.map(diary_exit_convert),
    }
}

fn diary_file_convert(diary_world_file: DiaryWorldFile) -> DiaryFile {
    DiaryFile {
        diary_file_name: diary_world_file.diary_file_name,
        diary_file_path: diary_world_file.diary_file_path,
        diary_file_size: diary_world_file.diary_file_size,
        diary_file_time: diary_world_file.diary_file_time,
    }
}

fn diary_refusal_convert(diary_refusal: DiaryFileRefusal) -> DiaryRefusal {
    match diary_refusal {
        DiaryFileRefusal::DiaryFilePath => DiaryRefusal::DiaryRefusalPath,
        DiaryFileRefusal::DiaryFileInput(diary_detail) => {
            DiaryRefusal::DiaryReadRefusal(diary_detail)
        }
        DiaryFileRefusal::DiaryFileOutput(diary_detail) => {
            DiaryRefusal::DiaryWriteRefusal(diary_detail)
        }
    }
}
