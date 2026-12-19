use super::child::courier_status_read;
use super::stream::{COURIER_CHUNK_BYTES, courier_pipe_read};

use cadroue_infrastructure::courier::contract::{
    COURIER_SLICE_MILLISECONDS, CourierStreamEnd, CourierStreamEvidence, CourierStreamOrder,
    CourierStreamSink,
};
use std::io::Read;
use std::os::windows::io::AsRawHandle;
use std::process::Child;
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};
const COURIER_WAIT_OBJECT: u32 = 0;
const COURIER_WAIT_TIMEOUT: u32 = 0x0000_0102;

#[link(name = "Kernel32")]
unsafe extern "system" {
    fn WaitForSingleObject(handle: usize, milliseconds: u32) -> u32;
    fn GetLastError() -> u32;
}

pub(super) fn courier_channel_run(
    courier_result: Result<Child, String>,
    courier_order: &CourierStreamOrder,
    courier_sink: &mut CourierStreamSink<'_>,
    courier_cancellation: &dyn Fn() -> bool,
) -> CourierStreamEvidence {
    let mut courier_child = match courier_result {
        Ok(courier_child) => courier_child,
        Err(courier_message) => {
            return CourierStreamEvidence {
                courier_stream_end: CourierStreamEnd::CourierStreamRefusal(courier_message),
                courier_stream_exit: false,
                courier_stream_cleanup: None,
                courier_stream_output: None,
                courier_stream_diagnostic: None,
            };
        }
    };
    let courier_output_stream = courier_child.stdout.take();
    let courier_diagnostic_stream = courier_child.stderr.take();
    let mut courier_guard = CourierStreamGuard::courier_guard_create(courier_child);
    let courier_output = courier_pipe_start(courier_output_stream);
    let courier_diagnostic = courier_pipe_start(courier_diagnostic_stream);
    let mut courier_output_failure = None;
    let mut courier_diagnostic_failure = None;
    let courier_result = courier_channel_check(
        &mut courier_guard,
        courier_order,
        courier_sink,
        &courier_output,
        &courier_diagnostic,
        &mut courier_output_failure,
        &mut courier_diagnostic_failure,
        courier_cancellation,
    );
    let mut courier_cleanup: Vec<String> = Vec::new();
    let courier_exit = if matches!(courier_result, Ok(Some(_))) {
        courier_guard.courier_guard_clear();
        true
    } else {
        courier_guard.courier_guard_stop(courier_order.courier_stream_timeout, &mut courier_cleanup)
    };
    if let Some(courier_child) = courier_guard.courier_child.take() {
        courier_cleanup.extend(courier_child_append(courier_child));
    }
    let courier_end = match courier_result {
        Ok(Some(courier_code)) => CourierStreamEnd::CourierStreamExit(courier_code),
        Ok(None) => CourierStreamEnd::CourierStreamStoppage,
        Err(courier_message) => CourierStreamEnd::CourierStreamUncertainty(courier_message),
    };
    courier_cleanup.extend(courier_pipe_accept(
        &courier_output,
        &mut *courier_sink.courier_stream_output,
        &mut courier_output_failure,
        Some((courier_order.courier_stream_drain, "the standard output")),
    ));
    courier_cleanup.extend(courier_pipe_accept(
        &courier_diagnostic,
        &mut *courier_sink.courier_stream_diagnostic,
        &mut courier_diagnostic_failure,
        Some((courier_order.courier_stream_drain, "the standard error")),
    ));
    CourierStreamEvidence {
        courier_stream_exit: courier_exit,
        courier_stream_end: courier_end,
        courier_stream_cleanup: (!courier_cleanup.is_empty()).then(|| courier_cleanup.join("; ")),
        courier_stream_output: courier_output_failure,
        courier_stream_diagnostic: courier_diagnostic_failure,
    }
}

struct CourierStreamGuard {
    courier_child: Option<Child>,
}

impl CourierStreamGuard {
    fn courier_guard_create(courier_child: Child) -> Self {
        Self {
            courier_child: Some(courier_child),
        }
    }

    fn courier_guard_clear(&mut self) {
        self.courier_child = None;
    }

    fn courier_guard_stop(
        &mut self,
        courier_stream_timeout: u64,
        courier_cleanup: &mut Vec<String>,
    ) -> bool {
        let Some(courier_child) = self.courier_child.as_mut() else {
            return false;
        };
        if let Err(courier_failure) = courier_child.kill() {
            courier_cleanup.push(format!(
                "the process could not be killed: {courier_failure}"
            ));
        }
        let courier_timeout = courier_stream_timeout.min(5_000) as u32;
        match unsafe {
            WaitForSingleObject(courier_child.as_raw_handle() as usize, courier_timeout)
        } {
            COURIER_WAIT_OBJECT => {
                self.courier_guard_clear();
                return true;
            }
            COURIER_WAIT_TIMEOUT => courier_cleanup.push(format!(
                "the process did not exit within {courier_timeout} ms"
            )),
            _ => {
                let courier_code = unsafe { GetLastError() };
                courier_cleanup.push(format!(
                    "the process exit wait failed (error {courier_code})"
                ));
            }
        }
        false
    }
}

impl Drop for CourierStreamGuard {
    fn drop(&mut self) {
        if let Some(mut courier_child) = self.courier_child.take() {
            let _ = courier_child.kill();
            let _ = courier_child_append(courier_child);
        }
    }
}

static COURIER_CHILD_POOL: Mutex<(Vec<Child>, bool)> = Mutex::new((Vec::new(), false));

fn courier_child_append(courier_child: Child) -> Option<String> {
    let mut courier_pool = COURIER_CHILD_POOL
        .lock()
        .unwrap_or_else(|courier_error| courier_error.into_inner());
    courier_pool.0.push(courier_child);
    if !courier_pool.1 {
        match thread::Builder::new().spawn(courier_guard_run) {
            Ok(_) => courier_pool.1 = true,
            Err(courier_failure) => {
                return Some(format!(
                    "handle retained, reap worker failed to start: {courier_failure}"
                ));
            }
        }
    }
    None
}

fn courier_guard_run() {
    loop {
        thread::sleep(Duration::from_millis(250));
        let mut courier_pool = COURIER_CHILD_POOL
            .lock()
            .unwrap_or_else(|courier_error| courier_error.into_inner());
        courier_pool.0.retain_mut(|courier_child| {
            if matches!(courier_child.try_wait(), Ok(Some(_))) {
                return false;
            }
            let _ = courier_child.kill();
            true
        });
        if courier_pool.0.is_empty() {
            courier_pool.1 = false;
            return;
        }
    }
}

fn courier_channel_check(
    courier_guard: &mut CourierStreamGuard,
    courier_order: &CourierStreamOrder,
    courier_sink: &mut CourierStreamSink<'_>,
    courier_output: &Receiver<Result<Vec<u8>, String>>,
    courier_diagnostic: &Receiver<Result<Vec<u8>, String>>,
    courier_output_failure: &mut Option<String>,
    courier_diagnostic_failure: &mut Option<String>,
    courier_cancellation: &dyn Fn() -> bool,
) -> Result<Option<i32>, String> {
    let courier_slice = Duration::from_millis(
        courier_order
            .courier_stream_slice
            .min(COURIER_SLICE_MILLISECONDS),
    );
    loop {
        courier_pipe_accept(
            courier_output,
            &mut *courier_sink.courier_stream_output,
            courier_output_failure,
            None,
        );
        courier_pipe_accept(
            courier_diagnostic,
            &mut *courier_sink.courier_stream_diagnostic,
            courier_diagnostic_failure,
            None,
        );
        if courier_cancellation() {
            return Ok(None);
        }
        let Some(courier_child) = courier_guard.courier_child.as_mut() else {
            return Err("the child process handle was absent during wait".to_owned());
        };
        match courier_status_read(courier_child) {
            Some(Ok(courier_code)) => return Ok(Some(courier_code)),
            Some(Err(courier_message)) => return Err(courier_message),
            None => thread::sleep(courier_slice),
        }
    }
}

fn courier_pipe_start<Reader>(courier_stream: Option<Reader>) -> Receiver<Result<Vec<u8>, String>>
where
    Reader: Read + Send + 'static,
{
    let (courier_sender, courier_receiver) = mpsc::sync_channel(64);
    if let Some(courier_stream) = courier_stream {
        let mut courier_worker = courier_sender.clone();
        if let Err(courier_failure) = thread::Builder::new().spawn(move || {
            if let Err(courier_message) = courier_pipe_read(
                courier_stream,
                &mut courier_worker,
                |_| COURIER_CHUNK_BYTES,
                |courier_sender, courier_reading| {
                    courier_sender.send(Ok(courier_reading.to_vec())).is_ok()
                },
            ) {
                let _ = courier_worker.send(Err(courier_message));
            }
        }) {
            let _ = courier_sender.send(Err(format!(
                "the pipe reader could not start: {courier_failure}"
            )));
        }
    } else {
        let _ = courier_sender.send(Err("the process pipe was absent".to_owned()));
    }
    courier_receiver
}

fn courier_pipe_accept(
    courier_receiver: &Receiver<Result<Vec<u8>, String>>,
    courier_callback: &mut dyn FnMut(&[u8]),
    courier_failure: &mut Option<String>,
    courier_drain: Option<(u64, &str)>,
) -> Option<String> {
    if courier_failure.is_some() {
        return None;
    }
    let courier_deadline = courier_drain.map(|(courier_window, _)| {
        Instant::now() + Duration::from_millis(courier_window.min(2_000))
    });
    let mut courier_count = 0;
    loop {
        if let Some(courier_deadline) = courier_deadline {
            if Instant::now() >= courier_deadline {
                return courier_drain.map(|(_, courier_name)| {
                    format!("{courier_name} pipe did not close after the run")
                });
            }
        } else if courier_count >= 32 {
            return None;
        }
        courier_count += 1;
        let courier_reading = match courier_deadline {
            Some(courier_deadline) => courier_receiver
                .recv_timeout(courier_deadline.saturating_duration_since(Instant::now())),
            None => courier_receiver
                .try_recv()
                .map_err(|_| RecvTimeoutError::Disconnected),
        };
        match courier_reading {
            Ok(Ok(courier_chunk)) => courier_callback(&courier_chunk),
            Ok(Err(courier_message)) => {
                *courier_failure = Some(courier_message);
                return None;
            }
            Err(RecvTimeoutError::Timeout) => {
                return courier_drain.map(|(_, courier_name)| {
                    format!("{courier_name} pipe did not close after the run")
                });
            }
            Err(RecvTimeoutError::Disconnected) => return None,
        }
    }
}
