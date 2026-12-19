pub mod contract;

use alloc::string::String;
use alloc::vec::Vec;

use cadroue_application::diary::contract::{
    DiaryContract as DiaryUnit, DiaryKind as DiaryUnitKind, DiaryRefusal as DiaryUnitRefusal,
};

use crate::diary::contract::{
    DiaryContract, DiaryEntry, DiaryExit, DiaryFile, DiaryKind, DiaryRefusal,
};
use crate::preference::PreferenceEntrance;
use crate::preference::contract::{PreferenceApplyResult, PreferenceContract, PreferenceSession};

pub struct DiarySession {
    diary_unit: cadroue_application::diary::DiaryEntrance,
    diary_verbose_flag: bool,
}

pub struct DiaryEntrance;

impl DiaryContract for DiaryEntrance {
    fn diary_create(
        &self,
        diary_unit: cadroue_application::diary::DiaryEntrance,
        diary_verbose_flag: bool,
    ) -> DiarySession {
        DiaryUnit::diary_verbosity_set(&diary_unit, diary_verbose_flag);
        DiarySession {
            diary_unit,
            diary_verbose_flag,
        }
    }

    fn diary_entries_read(
        &self,
        diary_session: &DiarySession,
        diary_since_sequence: u64,
        diary_max_count: usize,
    ) -> Vec<DiaryEntry> {
        DiaryUnit::diary_entries_read(
            &diary_session.diary_unit,
            diary_since_sequence,
            diary_max_count,
        )
        .into_iter()
        .map(|diary_entry| DiaryEntry {
            diary_entry_sequence: diary_entry.diary_entry_sequence,
            diary_entry_time: diary_entry.diary_entry_time,
            diary_entry_kind: diary_kind_convert(diary_entry.diary_entry_kind),
            diary_entry_summary: diary_entry.diary_entry_summary,
            diary_entry_detail: diary_entry.diary_entry_detail,
            diary_entry_span: diary_entry.diary_entry_span,
            diary_entry_exit: diary_entry.diary_entry_exit.map(|diary_exit| DiaryExit {
                diary_exit_code: diary_exit.diary_exit_code,
                diary_exit_key: diary_exit.diary_exit_key,
                diary_exit_symbol: diary_exit.diary_exit_symbol,
                diary_exit_visibility: diary_exit.diary_exit_visibility,
            }),
        })
        .collect()
    }

    fn diary_files_read(
        &self,
        diary_session: &DiarySession,
    ) -> Result<Vec<DiaryFile>, DiaryRefusal> {
        DiaryUnit::diary_files_read(&diary_session.diary_unit)
            .map(|diary_files| {
                diary_files
                    .into_iter()
                    .map(|diary_file| DiaryFile {
                        diary_file_name: diary_file.diary_file_name,
                        diary_file_path: diary_file.diary_file_path,
                        diary_file_size: diary_file.diary_file_size,
                        diary_file_time: diary_file.diary_file_time,
                    })
                    .collect()
            })
            .map_err(diary_refusal_convert)
    }

    fn diary_file_read(
        &self,
        diary_session: &DiarySession,
        diary_path: &str,
    ) -> Result<String, DiaryRefusal> {
        DiaryUnit::diary_file_read(&diary_session.diary_unit, diary_path)
            .map_err(diary_refusal_convert)
    }

    fn diary_folder_read(&self, diary_session: &DiarySession) -> String {
        DiaryUnit::diary_folder_read(&diary_session.diary_unit)
    }

    fn diary_verbosity_read(&self, diary_session: &DiarySession) -> bool {
        diary_session.diary_verbose_flag
    }

    fn diary_verbosity_sync(&self, diary_session: &mut DiarySession, diary_verbose_flag: bool) {
        diary_session.diary_verbose_flag = diary_verbose_flag;
        DiaryUnit::diary_verbosity_set(&diary_session.diary_unit, diary_verbose_flag);
    }

    fn diary_verbosity_set(
        &self,
        diary_session: &mut DiarySession,
        preference_session: &mut PreferenceSession,
        diary_verbose_flag: bool,
    ) -> Result<bool, DiaryRefusal> {
        let mut preference_snapshot =
            PreferenceContract::preference_snapshot_read(&PreferenceEntrance, preference_session)
                .map_err(|_| DiaryRefusal::DiaryRefusalSetting)?;
        preference_snapshot.preference_verbosity = diary_verbose_flag;
        let preference_reading = PreferenceContract::preference_direct_save(
            &PreferenceEntrance,
            preference_session,
            preference_snapshot,
        )
        .map_err(|_| DiaryRefusal::DiaryRefusalSetting)?;
        if !matches!(
            preference_reading.preference_commit_result,
            None | Some(PreferenceApplyResult::PreferenceApplyCompletion)
        ) {
            return Err(DiaryRefusal::DiaryRefusalSetting);
        }
        DiaryContract::diary_verbosity_sync(self, diary_session, diary_verbose_flag);
        Ok(diary_verbose_flag)
    }
}

fn diary_kind_convert(diary_kind: DiaryUnitKind) -> DiaryKind {
    match diary_kind {
        DiaryUnitKind::DiaryKindInfo => DiaryKind::DiaryKindInfo,
        DiaryUnitKind::DiaryKindLoading => DiaryKind::DiaryKindLoading,
        DiaryUnitKind::DiaryKindCaution => DiaryKind::DiaryKindCaution,
        DiaryUnitKind::DiaryKindFault => DiaryKind::DiaryKindFault,
        DiaryUnitKind::DiaryKindInteraction => DiaryKind::DiaryKindInteraction,
        DiaryUnitKind::DiaryKindWork => DiaryKind::DiaryKindWork,
        DiaryUnitKind::DiaryKindUi => DiaryKind::DiaryKindUi,
        DiaryUnitKind::DiaryKindMedia => DiaryKind::DiaryKindMedia,
    }
}

fn diary_refusal_convert(diary_refusal: DiaryUnitRefusal) -> DiaryRefusal {
    match diary_refusal {
        DiaryUnitRefusal::DiaryRefusalPath => DiaryRefusal::DiaryRefusalPath,
        DiaryUnitRefusal::DiaryReadRefusal(diary_detail) => {
            DiaryRefusal::DiaryReadRefusal(diary_detail)
        }
        DiaryUnitRefusal::DiaryWriteRefusal(diary_detail) => {
            DiaryRefusal::DiaryWriteRefusal(diary_detail)
        }
    }
}
