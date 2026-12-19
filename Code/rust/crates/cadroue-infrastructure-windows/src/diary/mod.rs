use std::collections::VecDeque;
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use cadroue_infrastructure::diary::contract::{
    DiaryFileRefusal, DiaryWorldEntry, DiaryWorldFile, DiaryWorldPort,
};

#[derive(Default)]
struct DiaryBuffer {
    diary_buffer_entries: VecDeque<DiaryWorldEntry>,
    diary_buffer_sequence: u64,
    diary_verbose_flag: bool,
}

pub struct DiaryEntrance {
    diary_folder_path: PathBuf,
    diary_active_path: PathBuf,
    diary_buffer_guard: Mutex<DiaryBuffer>,
    diary_file_guard: Mutex<()>,
}

impl Default for DiaryEntrance {
    fn default() -> Self {
        let diary_folder_path = std::env::var_os("APPDATA")
            .or_else(|| std::env::var_os("LOCALAPPDATA"))
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("Cadroue")
            .join("logs");
        let diary_file_name = format!("Cadroue-{}-{}.log", diary_time_read(), std::process::id());
        let diary_active_path = diary_folder_path.join(diary_file_name);
        Self {
            diary_folder_path,
            diary_active_path,
            diary_buffer_guard: Mutex::default(),
            diary_file_guard: Mutex::new(()),
        }
    }
}

impl DiaryWorldPort for DiaryEntrance {
    fn diary_entry_add(
        &self,
        mut diary_entry: DiaryWorldEntry,
        diary_capacity: usize,
    ) -> DiaryWorldEntry {
        let mut diary_guard = self
            .diary_buffer_guard
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        diary_guard.diary_buffer_sequence = diary_guard.diary_buffer_sequence.saturating_add(1);
        diary_entry.diary_entry_sequence = diary_guard.diary_buffer_sequence;
        diary_entry.diary_entry_time = diary_time_read();
        diary_guard
            .diary_buffer_entries
            .push_back(diary_entry.clone());
        while diary_guard.diary_buffer_entries.len() > diary_capacity {
            let _ = diary_guard.diary_buffer_entries.pop_front();
        }
        diary_entry
    }

    fn diary_line_append(&self, diary_line: &str) -> Result<(), DiaryFileRefusal> {
        let _diary_guard = self
            .diary_file_guard
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        fs::create_dir_all(&self.diary_folder_path)
            .map_err(|diary_fault| DiaryFileRefusal::DiaryFileOutput(diary_fault.to_string()))?;
        let mut diary_file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.diary_active_path)
            .map_err(|diary_fault| DiaryFileRefusal::DiaryFileOutput(diary_fault.to_string()))?;
        diary_file
            .write_all(diary_line.as_bytes())
            .map_err(|diary_fault| DiaryFileRefusal::DiaryFileOutput(diary_fault.to_string()))
    }

    fn diary_entries_read(
        &self,
        diary_since_sequence: u64,
        diary_max_count: usize,
    ) -> Vec<DiaryWorldEntry> {
        let diary_guard = self
            .diary_buffer_guard
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let diary_selection = diary_guard
            .diary_buffer_entries
            .iter()
            .filter(|diary_entry| diary_entry.diary_entry_sequence > diary_since_sequence)
            .cloned();
        if diary_max_count == 0 {
            diary_selection.collect()
        } else {
            diary_selection.take(diary_max_count).collect()
        }
    }

    fn diary_files_read(&self) -> Result<Vec<DiaryWorldFile>, DiaryFileRefusal> {
        use std::io::ErrorKind::NotFound;

        let diary_folder_entries = match fs::read_dir(&self.diary_folder_path) {
            Ok(diary_folder_entries) => diary_folder_entries,
            Err(diary_fault) if diary_fault.kind() == NotFound => return Ok(Vec::new()),
            Err(diary_fault) => {
                return Err(DiaryFileRefusal::DiaryFileInput(diary_fault.to_string()));
            }
        };
        let mut diary_files = Vec::new();
        for diary_item in diary_folder_entries {
            let diary_item = match diary_item {
                Ok(diary_item) => diary_item,
                Err(diary_fault) if diary_fault.kind() == NotFound => continue,
                Err(diary_fault) => {
                    return Err(DiaryFileRefusal::DiaryFileInput(diary_fault.to_string()));
                }
            };
            let diary_path = diary_item.path();
            if !diary_path
                .extension()
                .is_some_and(|diary_extension| diary_extension.eq_ignore_ascii_case("log"))
            {
                continue;
            }
            let diary_metadata = match diary_item.metadata() {
                Ok(diary_metadata) => diary_metadata,
                Err(diary_fault) if diary_fault.kind() == NotFound => continue,
                Err(diary_fault) => {
                    return Err(DiaryFileRefusal::DiaryFileInput(diary_fault.to_string()));
                }
            };
            if !diary_metadata.is_file() {
                continue;
            }
            let diary_file_name = diary_item.file_name().to_string_lossy().into_owned();
            let diary_file_time = diary_metadata
                .modified()
                .ok()
                .and_then(|diary_stamp| diary_stamp.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |diary_duration| diary_duration.as_millis() as u64);
            diary_files.push(DiaryWorldFile {
                diary_file_name,
                diary_file_path: diary_path.to_string_lossy().into_owned(),
                diary_file_size: diary_metadata.len(),
                diary_file_time,
            });
        }
        diary_files.sort_by(|diary_first_item, diary_second_item| {
            diary_second_item
                .diary_file_time
                .cmp(&diary_first_item.diary_file_time)
                .then_with(|| {
                    diary_second_item
                        .diary_file_name
                        .cmp(&diary_first_item.diary_file_name)
                })
        });
        Ok(diary_files)
    }

    fn diary_file_read(&self, diary_path: &str) -> Result<String, DiaryFileRefusal> {
        fs::read_to_string(diary_path)
            .map_err(|diary_fault| DiaryFileRefusal::DiaryFileInput(diary_fault.to_string()))
    }

    fn diary_folder_read(&self) -> String {
        self.diary_folder_path.to_string_lossy().into_owned()
    }

    fn diary_verbosity_read(&self) -> bool {
        let diary_guard = self
            .diary_buffer_guard
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        diary_guard.diary_verbose_flag
    }

    fn diary_verbosity_set(&self, diary_verbose_flag: bool) {
        let mut diary_guard = self
            .diary_buffer_guard
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        diary_guard.diary_verbose_flag = diary_verbose_flag;
    }
}

fn diary_time_read() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |diary_duration| diary_duration.as_millis() as u64)
}
