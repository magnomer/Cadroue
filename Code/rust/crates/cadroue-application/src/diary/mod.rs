pub mod contract;

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use cadroue_domain::diary::contract::{
    DiaryEntry as DomainEntry, DiaryExit as DomainExit, DiaryFile as DomainFile,
    DiaryKind as DomainKind, DiaryRefusal as DomainRefusal,
};
use cadroue_domain::supply::DomainSupply;

use crate::diary::contract::{
    DiaryContract, DiaryEntry, DiaryExit, DiaryFile, DiaryKind, DiaryRefusal,
};

#[derive(Clone)]
pub struct DiaryEntrance {
    diary_entrance_supply: Arc<DomainSupply>,
}

impl DiaryEntrance {
    pub(crate) fn diary_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        DiaryEntrance {
            diary_entrance_supply: domain_supply,
        }
    }
}

impl DiaryContract for DiaryEntrance {
    fn diary_entries_read(
        &self,
        diary_since_sequence: u64,
        diary_max_count: usize,
    ) -> Vec<DiaryEntry> {
        self.diary_entrance_supply
            .diary_store_port
            .diary_entries_read(diary_since_sequence, diary_max_count)
            .into_iter()
            .map(diary_entry_convert)
            .collect()
    }

    fn diary_files_read(&self) -> Result<Vec<DiaryFile>, DiaryRefusal> {
        self.diary_entrance_supply
            .diary_store_port
            .diary_files_read()
            .map(|diary_files| diary_files.into_iter().map(diary_file_convert).collect())
            .map_err(diary_refusal_convert)
    }

    fn diary_file_read(&self, diary_path: &str) -> Result<String, DiaryRefusal> {
        self.diary_entrance_supply
            .diary_store_port
            .diary_file_read(diary_path)
            .map_err(diary_refusal_convert)
    }

    fn diary_folder_read(&self) -> String {
        self.diary_entrance_supply
            .diary_store_port
            .diary_folder_read()
    }

    fn diary_verbosity_read(&self) -> bool {
        self.diary_entrance_supply
            .diary_store_port
            .diary_verbosity_read()
    }

    fn diary_verbosity_set(&self, diary_verbose_flag: bool) {
        self.diary_entrance_supply
            .diary_store_port
            .diary_verbosity_set(diary_verbose_flag);
    }
}

fn diary_kind_convert(diary_kind: DomainKind) -> DiaryKind {
    match diary_kind {
        DomainKind::DiaryKindInfo => DiaryKind::DiaryKindInfo,
        DomainKind::DiaryKindLoading => DiaryKind::DiaryKindLoading,
        DomainKind::DiaryKindCaution => DiaryKind::DiaryKindCaution,
        DomainKind::DiaryKindFault => DiaryKind::DiaryKindFault,
        DomainKind::DiaryKindInteraction => DiaryKind::DiaryKindInteraction,
        DomainKind::DiaryKindWork => DiaryKind::DiaryKindWork,
        DomainKind::DiaryKindUi => DiaryKind::DiaryKindUi,
        DomainKind::DiaryKindMedia => DiaryKind::DiaryKindMedia,
    }
}

fn diary_exit_convert(diary_exit: DomainExit) -> DiaryExit {
    DiaryExit {
        diary_exit_code: diary_exit.diary_exit_code,
        diary_exit_key: diary_exit.diary_exit_key,
        diary_exit_symbol: diary_exit.diary_exit_symbol,
        diary_exit_visibility: diary_exit.diary_exit_visibility,
    }
}

fn diary_entry_convert(diary_entry: DomainEntry) -> DiaryEntry {
    DiaryEntry {
        diary_entry_sequence: diary_entry.diary_entry_sequence,
        diary_entry_time: diary_entry.diary_entry_time,
        diary_entry_kind: diary_kind_convert(diary_entry.diary_entry_kind),
        diary_entry_summary: diary_entry.diary_entry_summary,
        diary_entry_detail: diary_entry.diary_entry_detail,
        diary_entry_span: diary_entry.diary_entry_span,
        diary_entry_exit: diary_entry.diary_entry_exit.map(diary_exit_convert),
    }
}

fn diary_file_convert(diary_file: DomainFile) -> DiaryFile {
    DiaryFile {
        diary_file_name: diary_file.diary_file_name,
        diary_file_path: diary_file.diary_file_path,
        diary_file_size: diary_file.diary_file_size,
        diary_file_time: diary_file.diary_file_time,
    }
}

fn diary_refusal_convert(diary_refusal: DomainRefusal) -> DiaryRefusal {
    match diary_refusal {
        DomainRefusal::DiaryRefusalPath => DiaryRefusal::DiaryRefusalPath,
        DomainRefusal::DiaryReadRefusal(diary_detail) => {
            DiaryRefusal::DiaryReadRefusal(diary_detail)
        }
        DomainRefusal::DiaryWriteRefusal(diary_detail) => {
            DiaryRefusal::DiaryWriteRefusal(diary_detail)
        }
    }
}
