mod path;

use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

use cadroue_infrastructure::diorama::contract::{
    DioramaFileRefusal, DioramaItem, DioramaState, DioramaWorldPort,
};

use self::path::{diorama_components_read, diorama_key_build};

const DIORAMA_RETRY_ATTEMPTS: u32 = 5;
const DIORAMA_RETRY_DELAY: u64 = 20;

static DIORAMA_TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[link(name = "kernel32")]
unsafe extern "system" {
    fn MoveFileExW(
        diorama_source: *const u16,
        diorama_target: *const u16,
        diorama_flag: u32,
    ) -> i32;
}

pub struct DioramaEntrance {
    diorama_root: PathBuf,
    diorama_guard: Mutex<()>,
}

impl Default for DioramaEntrance {
    fn default() -> Self {
        Self {
            diorama_root: std::env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(std::env::temp_dir)
                .join("Cadroue")
                .join("scenes"),
            diorama_guard: Mutex::new(()),
        }
    }
}

impl DioramaWorldPort for DioramaEntrance {
    fn diorama_catalogue_load(
        &self,
    ) -> Result<(DioramaState, Vec<DioramaItem>), DioramaFileRefusal> {
        let diorama_reader = match fs::read_dir(&self.diorama_root) {
            Ok(diorama_reader) => diorama_reader,
            Err(diorama_error) if diorama_error.kind() == ErrorKind::NotFound => {
                return Ok((DioramaState::DioramaStateAbsence, Vec::new()));
            }
            Err(diorama_error) => {
                return Err(DioramaFileRefusal::DioramaFileInput(
                    diorama_error.to_string(),
                ));
            }
        };
        let mut diorama_items = Vec::new();
        for diorama_entry in diorama_reader {
            let diorama_entry = diorama_entry.map_err(|diorama_error| {
                DioramaFileRefusal::DioramaFileInput(diorama_error.to_string())
            })?;
            let diorama_path = diorama_entry.path();
            let diorama_metadata = fs::metadata(&diorama_path).map_err(|diorama_error| {
                DioramaFileRefusal::DioramaFileInput(diorama_error.to_string())
            })?;
            if !diorama_metadata.is_file() {
                continue;
            }
            let Some(diorama_file_name) = diorama_path
                .file_name()
                .and_then(|diorama_os_name| diorama_os_name.to_str())
            else {
                continue;
            };
            if !diorama_file_name
                .as_bytes()
                .last_chunk::<5>()
                .is_some_and(|diorama_suffix| diorama_suffix.eq_ignore_ascii_case(b".json"))
            {
                continue;
            }
            let diorama_stem = diorama_path
                .file_stem()
                .and_then(|diorama_os_stem| diorama_os_stem.to_str())
                .unwrap_or(diorama_file_name)
                .to_owned();
            let diorama_content = diorama_content_read(&diorama_path)?;
            diorama_items.push(DioramaItem {
                diorama_item_name: diorama_stem,
                diorama_item_content: diorama_content,
            });
        }
        diorama_items.sort_by(|diorama_first_item, diorama_second_item| {
            diorama_first_item
                .diorama_item_name
                .cmp(&diorama_second_item.diorama_item_name)
        });
        Ok((DioramaState::DioramaStatePresence, diorama_items))
    }

    fn diorama_startup_load(&self) -> Result<Option<String>, DioramaFileRefusal> {
        let diorama_target = diorama_startup_resolve(&self.diorama_root);
        match diorama_target.try_exists() {
            Ok(true) => diorama_content_read(&diorama_target).map(Some),
            Ok(false) => Ok(None),
            Err(diorama_error) => Err(DioramaFileRefusal::DioramaFileInput(
                diorama_error.to_string(),
            )),
        }
    }

    fn diorama_startup_save(&self, diorama_content: &str) -> Result<(), DioramaFileRefusal> {
        let diorama_target = diorama_startup_resolve(&self.diorama_root);
        diorama_parent_prepare(&diorama_target)?;
        diorama_atomic_write(&diorama_target, diorama_content, false)
    }

    fn diorama_entry_save(
        &self,
        diorama_name: &str,
        diorama_content: &str,
        diorama_creation: bool,
    ) -> Result<String, DioramaFileRefusal> {
        let _diorama_guard = self
            .diorama_guard
            .lock()
            .unwrap_or_else(|diorama_poison| diorama_poison.into_inner());
        let diorama_filename = diorama_key_build(diorama_name);
        let diorama_target = self.diorama_root.join(&diorama_filename);
        diorama_parent_prepare(&diorama_target)?;
        diorama_atomic_write(&diorama_target, diorama_content, diorama_creation)?;
        Ok(diorama_name.to_owned())
    }

    fn diorama_entry_delete(&self, diorama_name: &str) -> Result<bool, DioramaFileRefusal> {
        let _diorama_guard = self
            .diorama_guard
            .lock()
            .unwrap_or_else(|diorama_poison| diorama_poison.into_inner());
        let diorama_filename = diorama_key_build(diorama_name);
        let diorama_target = self.diorama_root.join(diorama_filename);
        match fs::remove_file(&diorama_target) {
            Ok(()) => Ok(true),
            Err(diorama_error) if diorama_error.kind() == ErrorKind::NotFound => Ok(false),
            Err(diorama_error) => Err(DioramaFileRefusal::DioramaFileOutput(
                diorama_error.to_string(),
            )),
        }
    }

    fn diorama_file_export(
        &self,
        diorama_path: &str,
        diorama_content: &str,
    ) -> Result<(), DioramaFileRefusal> {
        let diorama_target = Path::new(diorama_path);
        if diorama_managed_check(&self.diorama_root, diorama_target)? {
            return Err(DioramaFileRefusal::DioramaFileOutput(String::from(
                "diorama export target is inside managed storage",
            )));
        }
        diorama_parent_prepare(diorama_target)?;
        diorama_atomic_write(diorama_target, diorama_content, false)
    }

    fn diorama_file_import(&self, diorama_path: &str) -> Result<String, DioramaFileRefusal> {
        diorama_content_read(Path::new(diorama_path))
    }
}

fn diorama_startup_resolve(diorama_root: &Path) -> PathBuf {
    diorama_root.join("state").join("startup.json")
}

fn diorama_managed_check(
    diorama_root: &Path,
    diorama_target: &Path,
) -> Result<bool, DioramaFileRefusal> {
    let diorama_normalized_root = diorama_path_normalize(diorama_root)?;
    let diorama_normalized_target = diorama_path_normalize(diorama_target)?;
    Ok(diorama_normalized_target.starts_with(&diorama_normalized_root))
}

fn diorama_path_normalize(diorama_path: &Path) -> Result<Vec<String>, DioramaFileRefusal> {
    let diorama_absolute_path = if diorama_path.is_absolute() {
        diorama_path.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|diorama_error| {
                DioramaFileRefusal::DioramaFileOutput(diorama_error.to_string())
            })?
            .join(diorama_path)
    };
    let mut diorama_prefix_path = diorama_absolute_path.as_path();
    let mut diorama_tail_list: Vec<OsString> = Vec::new();
    let diorama_resolved_path = loop {
        match fs::canonicalize(diorama_prefix_path) {
            Ok(mut diorama_canonical_path) => {
                for diorama_tail in diorama_tail_list.into_iter().rev() {
                    diorama_canonical_path.push(diorama_tail);
                }
                break diorama_canonical_path;
            }
            Err(_) => {
                if let Some(diorama_name) = diorama_prefix_path.file_name() {
                    diorama_tail_list.push(diorama_name.to_os_string());
                    if let Some(diorama_parent) = diorama_prefix_path.parent() {
                        diorama_prefix_path = diorama_parent;
                        continue;
                    }
                }
                break diorama_absolute_path;
            }
        }
    };
    Ok(diorama_components_read(&diorama_resolved_path))
}

fn diorama_parent_prepare(diorama_target: &Path) -> Result<(), DioramaFileRefusal> {
    if let Some(diorama_parent) = diorama_target
        .parent()
        .filter(|diorama_folder| !diorama_folder.as_os_str().is_empty())
    {
        fs::create_dir_all(diorama_parent).map_err(|diorama_error| {
            DioramaFileRefusal::DioramaFileOutput(diorama_error.to_string())
        })?;
    }
    Ok(())
}

fn diorama_content_read(diorama_target: &Path) -> Result<String, DioramaFileRefusal> {
    let mut diorama_attempt = 0;
    loop {
        match fs::read_to_string(diorama_target) {
            Ok(diorama_content) => return Ok(diorama_content),
            Err(diorama_error)
                if diorama_sharing_check(&diorama_error)
                    && diorama_attempt + 1 < DIORAMA_RETRY_ATTEMPTS =>
            {
                diorama_attempt += 1;
                thread::sleep(Duration::from_millis(DIORAMA_RETRY_DELAY));
            }
            Err(diorama_error) if diorama_error.kind() == ErrorKind::InvalidData => {
                return Err(DioramaFileRefusal::DioramaFileCorruption);
            }
            Err(diorama_error) => {
                return Err(DioramaFileRefusal::DioramaFileInput(
                    diorama_error.to_string(),
                ));
            }
        }
    }
}

fn diorama_atomic_write(
    diorama_target: &Path,
    diorama_content: &str,
    diorama_creation: bool,
) -> Result<(), DioramaFileRefusal> {
    let diorama_sequence = DIORAMA_TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let mut diorama_temp_name = diorama_target.as_os_str().to_os_string();
    diorama_temp_name.push(format!(".tmp.{}.{diorama_sequence}", std::process::id()));
    let diorama_temp_path = PathBuf::from(diorama_temp_name);
    let mut diorama_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&diorama_temp_path)
        .map_err(|diorama_error| {
            DioramaFileRefusal::DioramaFileOutput(diorama_error.to_string())
        })?;
    let diorama_write_result = diorama_file
        .write_all(diorama_content.as_bytes())
        .and_then(|()| diorama_file.sync_all());
    drop(diorama_file);
    if let Err(diorama_error) = diorama_write_result {
        let _ = fs::remove_file(&diorama_temp_path);
        return Err(DioramaFileRefusal::DioramaFileOutput(
            diorama_error.to_string(),
        ));
    }
    let mut diorama_attempt = 0;
    loop {
        let diorama_result = if diorama_creation {
            diorama_file_create(&diorama_temp_path, diorama_target)
        } else {
            fs::rename(&diorama_temp_path, diorama_target)
        };
        match diorama_result {
            Ok(()) => return Ok(()),
            Err(diorama_error)
                if diorama_sharing_check(&diorama_error)
                    && diorama_attempt + 1 < DIORAMA_RETRY_ATTEMPTS =>
            {
                diorama_attempt += 1;
                thread::sleep(Duration::from_millis(DIORAMA_RETRY_DELAY));
            }
            Err(diorama_error) => {
                let _ = fs::remove_file(&diorama_temp_path);
                return Err(DioramaFileRefusal::DioramaFileOutput(
                    diorama_error.to_string(),
                ));
            }
        }
    }
}

fn diorama_file_create(diorama_source: &Path, diorama_target: &Path) -> std::io::Result<()> {
    let diorama_source: Vec<u16> = diorama_source
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect();
    let diorama_target: Vec<u16> = diorama_target
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect();
    if unsafe { MoveFileExW(diorama_source.as_ptr(), diorama_target.as_ptr(), 0) } == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

fn diorama_sharing_check(diorama_error: &std::io::Error) -> bool {
    diorama_error.kind() == ErrorKind::PermissionDenied
        || matches!(diorama_error.raw_os_error(), Some(5 | 32 | 33))
}
