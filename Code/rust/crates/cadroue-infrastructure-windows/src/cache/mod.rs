use std::fmt::Write as _;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, UNIX_EPOCH};

use cadroue_infrastructure::cache::contract::{CacheCategory, CacheSignature, CacheWorldPort};

const CACHE_RETRY_ATTEMPTS: u32 = 5;
const CACHE_RETRY_DELAY: u64 = 20;

static CACHE_TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub struct CacheEntrance {
    cache_root: PathBuf,
    cache_guard: Mutex<()>,
}

impl Default for CacheEntrance {
    fn default() -> Self {
        Self {
            cache_root: std::env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(std::env::temp_dir)
                .join("Cadroue")
                .join("cache"),
            cache_guard: Mutex::new(()),
        }
    }
}

impl CacheWorldPort for CacheEntrance {
    fn cache_stamp_read(
        &self,
        cache_path: &str,
        cache_duration: u64,
    ) -> Result<CacheSignature, String> {
        let cache_metadata =
            fs::metadata(cache_path).map_err(|cache_error| cache_error.to_string())?;
        let cache_stamp_time = match cache_metadata
            .modified()
            .map_err(|cache_error| cache_error.to_string())?
            .duration_since(UNIX_EPOCH)
        {
            Ok(cache_span) => i64::try_from(cache_span.as_millis()).unwrap_or(0),
            Err(cache_offset_fault) => i64::try_from(cache_offset_fault.duration().as_millis())
                .map(|cache_milliseconds| -cache_milliseconds)
                .unwrap_or(0),
        };
        Ok(CacheSignature {
            cache_signature_path: cache_path.to_owned(),
            cache_signature_size: cache_metadata.len(),
            cache_signature_time: cache_stamp_time,
            cache_signature_duration: cache_duration,
        })
    }

    fn cache_entry_read(
        &self,
        cache_category: CacheCategory,
        cache_signature: &CacheSignature,
    ) -> Result<Option<Vec<u8>>, String> {
        cache_file_read(&self.cache_entry_resolve(cache_category, cache_signature))
    }

    fn cache_entry_save(
        &self,
        cache_category: CacheCategory,
        cache_signature: &CacheSignature,
        cache_payload: &[u8],
    ) -> Result<bool, String> {
        self.cache_file_save(
            &self.cache_entry_resolve(cache_category, cache_signature),
            cache_payload,
        )?;
        Ok(true)
    }

    fn cache_chain_read(&self, cache_batch: [u8; 16]) -> Result<Option<Vec<u8>>, String> {
        cache_file_read(&self.cache_chain_resolve(cache_batch))
    }

    fn cache_chain_save(&self, cache_batch: [u8; 16], cache_content: &str) -> Result<(), String> {
        self.cache_file_save(
            &self.cache_chain_resolve(cache_batch),
            cache_content.as_bytes(),
        )
    }

    fn cache_chain_delete(&self, cache_batch: [u8; 16]) -> Result<(), String> {
        self.cache_file_remove(&self.cache_chain_resolve(cache_batch))
    }
}

impl CacheEntrance {
    fn cache_file_save(&self, cache_target: &Path, cache_bytes: &[u8]) -> Result<(), String> {
        let _cache_guard = self
            .cache_guard
            .lock()
            .unwrap_or_else(|cache_poison| cache_poison.into_inner());
        if let Some(cache_parent) = cache_target.parent() {
            fs::create_dir_all(cache_parent).map_err(|cache_error| cache_error.to_string())?;
        }
        cache_atomic_write(cache_target, cache_bytes)
    }

    fn cache_file_remove(&self, cache_target: &Path) -> Result<(), String> {
        let _cache_guard = self
            .cache_guard
            .lock()
            .unwrap_or_else(|cache_poison| cache_poison.into_inner());
        match fs::remove_file(cache_target) {
            Ok(()) => Ok(()),
            Err(cache_error) if cache_error.kind() == ErrorKind::NotFound => Ok(()),
            Err(cache_error) => Err(cache_error.to_string()),
        }
    }

    fn cache_entry_resolve(
        &self,
        cache_category: CacheCategory,
        cache_signature: &CacheSignature,
    ) -> PathBuf {
        let cache_folder = match cache_category {
            CacheCategory::CacheCategoryFinding => "finding",
            CacheCategory::CacheCategoryPlan => "plan",
            CacheCategory::CacheCategoryAnchor => "anchor",
            CacheCategory::CacheCategoryPeak => "peak",
        };
        let cache_hash = cache_signature_resolve(cache_signature);
        self.cache_root
            .join(cache_folder)
            .join(format!("{cache_hash:016x}.bin"))
    }

    fn cache_chain_resolve(&self, cache_batch: [u8; 16]) -> PathBuf {
        let mut cache_hex = String::with_capacity(32);
        for cache_byte in cache_batch {
            let _ = write!(cache_hex, "{cache_byte:02x}");
        }
        self.cache_root
            .join("chain")
            .join(format!("{cache_hex}.json"))
    }
}

fn cache_file_read(cache_target: &Path) -> Result<Option<Vec<u8>>, String> {
    match fs::read(cache_target) {
        Ok(cache_bytes) => Ok(Some(cache_bytes)),
        Err(cache_error) if cache_error.kind() == ErrorKind::NotFound => Ok(None),
        Err(cache_error) => Err(cache_error.to_string()),
    }
}

fn cache_signature_resolve(cache_signature: &CacheSignature) -> u64 {
    let mut cache_state: u64 = 0xcbf2_9ce4_8422_2325;
    for cache_byte in cache_signature
        .cache_signature_path
        .bytes()
        .map(|cache_char| cache_char.to_ascii_lowercase())
        .chain(cache_signature.cache_signature_size.to_le_bytes())
        .chain(cache_signature.cache_signature_time.to_le_bytes())
        .chain(cache_signature.cache_signature_duration.to_le_bytes())
    {
        cache_state ^= u64::from(cache_byte);
        cache_state = cache_state.wrapping_mul(0x0100_0000_01b3);
    }
    cache_state
}

fn cache_atomic_write(cache_target: &Path, cache_bytes: &[u8]) -> Result<(), String> {
    let cache_sequence = CACHE_TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let mut cache_temp_name = cache_target.as_os_str().to_os_string();
    cache_temp_name.push(format!(".tmp.{}.{cache_sequence}", std::process::id()));
    let cache_temp_path = PathBuf::from(cache_temp_name);
    let mut cache_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&cache_temp_path)
        .map_err(|cache_error| cache_error.to_string())?;
    let cache_write_result = cache_file
        .write_all(cache_bytes)
        .and_then(|()| cache_file.sync_all());
    drop(cache_file);
    if let Err(cache_error) = cache_write_result {
        let _ = fs::remove_file(&cache_temp_path);
        return Err(cache_error.to_string());
    }
    let mut cache_attempt = 0;
    loop {
        match fs::rename(&cache_temp_path, cache_target) {
            Ok(()) => return Ok(()),
            Err(cache_error)
                if (cache_error.kind() == ErrorKind::PermissionDenied
                    || matches!(cache_error.raw_os_error(), Some(5 | 32 | 33)))
                    && cache_attempt + 1 < CACHE_RETRY_ATTEMPTS =>
            {
                cache_attempt += 1;
                thread::sleep(Duration::from_millis(CACHE_RETRY_DELAY));
            }
            Err(cache_error) => {
                let _ = fs::remove_file(&cache_temp_path);
                return Err(cache_error.to_string());
            }
        }
    }
}
