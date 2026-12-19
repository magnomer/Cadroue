use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

use cadroue_infrastructure::vault::contract::{VaultCategory, VaultStorageMode, VaultWorldPort};

const VAULT_RETRY_ATTEMPTS: u32 = 5;
const VAULT_RETRY_DELAY: u64 = 20;

static VAULT_TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub struct VaultEntrance {
    vault_root: PathBuf,
    vault_guard: Mutex<()>,
}

impl Default for VaultEntrance {
    fn default() -> Self {
        Self {
            vault_root: std::env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(std::env::temp_dir)
                .join("Cadroue")
                .join("workspace")
                .join("vault"),
            vault_guard: Mutex::new(()),
        }
    }
}

impl VaultWorldPort for VaultEntrance {
    fn vault_entry_read(
        &self,
        vault_category: VaultCategory,
        vault_path: &str,
        vault_mode: &VaultStorageMode,
    ) -> Result<Option<Vec<u8>>, String> {
        let vault_target = self.vault_target_build(vault_category, vault_path, vault_mode);
        vault_file_read(&vault_target)
    }

    fn vault_entry_write(
        &self,
        vault_category: VaultCategory,
        vault_path: &str,
        vault_mode: &VaultStorageMode,
        vault_content: &str,
    ) -> Result<(), String> {
        let _vault_guard = self
            .vault_guard
            .lock()
            .unwrap_or_else(|vault_poison| vault_poison.into_inner());
        let vault_target = self.vault_target_build(vault_category, vault_path, vault_mode);
        vault_atomic_write(&vault_target, vault_content)
    }

    fn vault_entry_update(
        &self,
        vault_category: VaultCategory,
        vault_path: &str,
        vault_mode: &VaultStorageMode,
        vault_operation: &mut dyn FnMut(Option<Vec<u8>>) -> Option<String>,
    ) -> Result<(), String> {
        let _vault_guard = self
            .vault_guard
            .lock()
            .unwrap_or_else(|vault_poison| vault_poison.into_inner());
        let vault_target = self.vault_target_build(vault_category, vault_path, vault_mode);
        let vault_entry = vault_file_read(&vault_target)?;
        let Some(vault_content) = vault_operation(vault_entry) else {
            return Ok(());
        };
        vault_atomic_write(&vault_target, &vault_content)
    }
}

impl VaultEntrance {
    fn vault_target_build(
        &self,
        vault_category: VaultCategory,
        vault_path: &str,
        vault_mode: &VaultStorageMode,
    ) -> PathBuf {
        let vault_folder = match vault_category {
            VaultCategory::VaultCategoryEdit => "edit",
            VaultCategory::VaultCategoryAudio => "audio",
            VaultCategory::VaultCategoryDetector => "detector",
        };
        match vault_mode {
            VaultStorageMode::VaultFileMode => {
                PathBuf::from(format!("{vault_path}.{vault_folder}.cad"))
            }
            VaultStorageMode::VaultFolderMode(vault_custom) => {
                let vault_hash = vault_hash_resolve(vault_path);
                let vault_base = if vault_custom.trim().is_empty() {
                    self.vault_root.clone()
                } else {
                    PathBuf::from(vault_custom.trim()).join("vault")
                };
                vault_base
                    .join(vault_folder)
                    .join(format!("{vault_hash:016x}.json"))
            }
        }
    }
}

fn vault_file_read(vault_target: &Path) -> Result<Option<Vec<u8>>, String> {
    let mut vault_attempt = 0;
    loop {
        match fs::read(vault_target) {
            Ok(vault_bytes) => return Ok(Some(vault_bytes)),
            Err(vault_error) if vault_error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(vault_error)
                if vault_sharing_check(&vault_error)
                    && vault_attempt + 1 < VAULT_RETRY_ATTEMPTS =>
            {
                vault_attempt += 1;
                thread::sleep(Duration::from_millis(VAULT_RETRY_DELAY));
            }
            Err(vault_error) => return Err(vault_error.to_string()),
        }
    }
}

fn vault_hash_resolve(vault_path: &str) -> u64 {
    let mut vault_state: u64 = 0xcbf2_9ce4_8422_2325;
    for vault_byte in vault_path
        .bytes()
        .map(|vault_char| vault_char.to_ascii_lowercase())
    {
        vault_state ^= u64::from(vault_byte);
        vault_state = vault_state.wrapping_mul(0x0100_0000_01b3);
    }
    vault_state
}

fn vault_atomic_write(vault_target: &Path, vault_content: &str) -> Result<(), String> {
    if let Some(vault_parent) = vault_target.parent() {
        fs::create_dir_all(vault_parent).map_err(|vault_error| vault_error.to_string())?;
    }
    let vault_sequence = VAULT_TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let mut vault_temp_name = vault_target.as_os_str().to_os_string();
    vault_temp_name.push(format!(".tmp.{}.{vault_sequence}", std::process::id()));
    let vault_temp_path = PathBuf::from(vault_temp_name);
    let mut vault_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&vault_temp_path)
        .map_err(|vault_error| vault_error.to_string())?;
    let vault_write_result = vault_file
        .write_all(vault_content.as_bytes())
        .and_then(|()| vault_file.sync_all());
    drop(vault_file);
    if let Err(vault_error) = vault_write_result {
        let _ = fs::remove_file(&vault_temp_path);
        return Err(vault_error.to_string());
    }
    let mut vault_attempt = 0;
    loop {
        match fs::rename(&vault_temp_path, vault_target) {
            Ok(()) => return Ok(()),
            Err(vault_error)
                if vault_sharing_check(&vault_error)
                    && vault_attempt + 1 < VAULT_RETRY_ATTEMPTS =>
            {
                vault_attempt += 1;
                thread::sleep(Duration::from_millis(VAULT_RETRY_DELAY));
            }
            Err(vault_error) => {
                let _ = fs::remove_file(&vault_temp_path);
                return Err(vault_error.to_string());
            }
        }
    }
}

fn vault_sharing_check(vault_error: &std::io::Error) -> bool {
    vault_error.kind() == ErrorKind::PermissionDenied
        || matches!(vault_error.raw_os_error(), Some(5 | 32 | 33))
}
