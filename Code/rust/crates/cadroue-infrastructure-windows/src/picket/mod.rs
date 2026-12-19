use crate::preference::PreferenceEntrance;
use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

use cadroue_infrastructure::picket::contract::{PicketCallback, PicketGuard, PicketWorldPort};

const PICKET_NOTIFY_MASK: u32 = 0x0000_0001;
const PICKET_INVALID_TOKEN: isize = -1;
const PICKET_WAIT_OBJECT: u32 = 0;
const PICKET_POLL_SLICE: u32 = 100;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn FindFirstChangeNotificationW(
        picket_path: *const u16,
        picket_subtree: i32,
        picket_filter: u32,
    ) -> isize;
    fn FindNextChangeNotification(picket_handle: *mut c_void) -> i32;
    fn FindCloseChangeNotification(picket_handle: *mut c_void) -> i32;
    fn WaitForSingleObject(picket_handle: usize, picket_milliseconds: u32) -> u32;
}

struct PicketStopGuard {
    picket_stop_flag: Arc<AtomicBool>,
}

impl Drop for PicketStopGuard {
    fn drop(&mut self) {
        self.picket_stop_flag.store(true, Ordering::SeqCst);
    }
}

pub struct PicketEntrance {
    picket_preference: Arc<PreferenceEntrance>,
    picket_revision: Arc<AtomicU64>,
}

impl PicketEntrance {
    pub(crate) fn picket_entrance_create(picket_preference: Arc<PreferenceEntrance>) -> Self {
        Self {
            picket_preference,
            picket_revision: Arc::new(AtomicU64::new(0)),
        }
    }
}

impl PicketWorldPort for PicketEntrance {
    fn picket_start(
        &self,
        picket_interval: u64,
        mut picket_callback: PicketCallback,
    ) -> Option<PicketGuard> {
        let picket_stop_flag = Arc::new(AtomicBool::new(false));
        let picket_thread_flag = Arc::clone(&picket_stop_flag);
        let picket_thread_revision = Arc::clone(&self.picket_revision);
        let picket_folder = self
            .picket_preference
            .preference_workspace_claim()
            .ok()?
            .preference_root_read()
            .to_path_buf();
        let picket_delay = Duration::from_millis(picket_interval.max(10));
        let picket_spawn = thread::Builder::new().spawn(move || {
            picket_loop_run(
                picket_folder,
                picket_delay,
                picket_thread_flag,
                picket_thread_revision,
                &mut picket_callback,
            );
        });
        match picket_spawn {
            Ok(_picket_thread) => Some(Box::new(PicketStopGuard { picket_stop_flag })),
            Err(_) => None,
        }
    }

    fn picket_revision_read(&self) -> u64 {
        self.picket_revision.load(Ordering::Acquire)
    }
}

fn picket_loop_run(
    picket_folder: PathBuf,
    picket_delay: Duration,
    picket_stop_flag: Arc<AtomicBool>,
    picket_revision: Arc<AtomicU64>,
    picket_callback: &mut PicketCallback,
) {
    let picket_buffer: Vec<u16> = picket_folder.as_os_str().encode_wide().chain([0]).collect();
    while !picket_stop_flag.load(Ordering::Acquire) {
        let picket_token =
            unsafe { FindFirstChangeNotificationW(picket_buffer.as_ptr(), 0, PICKET_NOTIFY_MASK) };
        if picket_token == PICKET_INVALID_TOKEN || picket_token == 0 {
            thread::sleep(picket_delay);
            continue;
        }
        let picket_pointer = picket_token as *mut c_void;
        while !picket_stop_flag.load(Ordering::Acquire) {
            let picket_signal =
                unsafe { WaitForSingleObject(picket_pointer as usize, PICKET_POLL_SLICE) };
            if picket_signal == PICKET_WAIT_OBJECT {
                thread::sleep(picket_delay);
                if picket_stop_flag.load(Ordering::Acquire) {
                    break;
                }
                let picket_status = unsafe { FindNextChangeNotification(picket_pointer) };
                picket_revision.fetch_add(1, Ordering::AcqRel);
                picket_callback();
                if picket_status == 0 {
                    break;
                }
            }
        }
        unsafe {
            let _ = FindCloseChangeNotification(picket_pointer);
        }
    }
}
