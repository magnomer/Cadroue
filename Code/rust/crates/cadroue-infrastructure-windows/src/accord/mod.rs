use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

use cadroue_infrastructure::accord::contract::{AccordFileRefusal, AccordWorldPort};

const ACCORD_FILE_NAME: &str = "keybindings.json";
const ACCORD_RETRY_ATTEMPTS: u32 = 5;
const ACCORD_RETRY_DELAY: u64 = 20;

static ACCORD_TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub struct AccordEntrance {
    accord_root: PathBuf,
    accord_guard: Mutex<()>,
}

impl Default for AccordEntrance {
    fn default() -> Self {
        Self {
            accord_root: std::env::var_os("APPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(std::env::temp_dir)
                .join("Cadroue"),
            accord_guard: Mutex::new(()),
        }
    }
}

impl AccordWorldPort for AccordEntrance {
    fn accord_file_load(&self) -> Result<Option<String>, AccordFileRefusal> {
        let accord_target = self.accord_root.join(ACCORD_FILE_NAME);
        accord_content_read(&accord_target)
    }

    fn accord_file_save(&self, accord_content: &str) -> Result<(), AccordFileRefusal> {
        let _accord_guard = self
            .accord_guard
            .lock()
            .unwrap_or_else(|accord_poison| accord_poison.into_inner());
        let accord_target = self.accord_root.join(ACCORD_FILE_NAME);
        if let Some(accord_parent) = accord_target
            .parent()
            .filter(|accord_folder| !accord_folder.as_os_str().is_empty())
        {
            fs::create_dir_all(accord_parent).map_err(|accord_error| {
                AccordFileRefusal::AccordFileOutput(accord_error.to_string())
            })?;
        }
        accord_atomic_write(&accord_target, accord_content)
    }
}

fn accord_content_read(accord_target: &Path) -> Result<Option<String>, AccordFileRefusal> {
    let mut accord_attempt = 0;
    loop {
        match fs::read_to_string(accord_target) {
            Ok(accord_content) => return Ok(Some(accord_content)),
            Err(accord_error) if accord_error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(accord_error)
                if accord_sharing_check(&accord_error)
                    && accord_attempt + 1 < ACCORD_RETRY_ATTEMPTS =>
            {
                accord_attempt += 1;
                thread::sleep(Duration::from_millis(ACCORD_RETRY_DELAY));
            }
            Err(accord_error) if accord_error.kind() == ErrorKind::InvalidData => {
                return Err(AccordFileRefusal::AccordFileCorruption);
            }
            Err(accord_error) => {
                return Err(AccordFileRefusal::AccordFileInput(accord_error.to_string()));
            }
        }
    }
}

fn accord_atomic_write(
    accord_target: &Path,
    accord_content: &str,
) -> Result<(), AccordFileRefusal> {
    let accord_sequence = ACCORD_TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let mut accord_temp_name = accord_target.as_os_str().to_os_string();
    accord_temp_name.push(format!(".tmp.{}.{accord_sequence}", std::process::id()));
    let accord_temp_path = PathBuf::from(accord_temp_name);
    let mut accord_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&accord_temp_path)
        .map_err(|accord_error| AccordFileRefusal::AccordFileOutput(accord_error.to_string()))?;
    let accord_write_result = accord_file
        .write_all(accord_content.as_bytes())
        .and_then(|()| accord_file.sync_all());
    drop(accord_file);
    if let Err(accord_error) = accord_write_result {
        let _ = fs::remove_file(&accord_temp_path);
        return Err(AccordFileRefusal::AccordFileOutput(
            accord_error.to_string(),
        ));
    }
    let mut accord_attempt = 0;
    loop {
        match fs::rename(&accord_temp_path, accord_target) {
            Ok(()) => return Ok(()),
            Err(accord_error)
                if accord_sharing_check(&accord_error)
                    && accord_attempt + 1 < ACCORD_RETRY_ATTEMPTS =>
            {
                accord_attempt += 1;
                thread::sleep(Duration::from_millis(ACCORD_RETRY_DELAY));
            }
            Err(accord_error) => {
                let _ = fs::remove_file(&accord_temp_path);
                return Err(AccordFileRefusal::AccordFileOutput(
                    accord_error.to_string(),
                ));
            }
        }
    }
}

fn accord_sharing_check(accord_error: &std::io::Error) -> bool {
    accord_error.kind() == ErrorKind::PermissionDenied
        || matches!(accord_error.raw_os_error(), Some(5 | 32 | 33))
}
