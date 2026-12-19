use std::io::{ErrorKind, Read};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use cadroue_infrastructure::courier::contract::{COURIER_PIPE_MILLISECONDS, CourierStream};

pub(super) const COURIER_CHUNK_BYTES: usize = 8 * 1024;

pub(super) struct CourierStreamCapture {
    courier_stream_signal: Receiver<()>,
    courier_stream_state: Arc<Mutex<CourierStream>>,
}

pub(super) fn courier_stream_start<Reader>(
    courier_stream: Option<Reader>,
    courier_bound_bytes: usize,
    courier_tail_flag: bool,
    courier_limit: Arc<AtomicBool>,
) -> CourierStreamCapture
where
    Reader: Read + Send + 'static,
{
    let courier_state = Arc::new(Mutex::new(CourierStream::default()));
    let (courier_sender, courier_receiver) = mpsc::channel();
    match courier_stream {
        Some(courier_stream) => {
            let courier_capture = Arc::clone(&courier_state);
            thread::spawn(move || {
                courier_stream_retain(
                    courier_stream,
                    courier_bound_bytes,
                    courier_tail_flag,
                    courier_limit,
                    courier_capture,
                );
                let _ = courier_sender.send(());
            });
        }
        None => {
            let _ = courier_sender.send(());
        }
    }
    CourierStreamCapture {
        courier_stream_signal: courier_receiver,
        courier_stream_state: courier_state,
    }
}

pub(super) fn courier_pipe_read<Reader: Read, State>(
    mut courier_stream: Reader,
    courier_state: &mut State,
    mut courier_want: impl FnMut(&State) -> usize,
    mut courier_action: impl FnMut(&mut State, &[u8]) -> bool,
) -> Result<(), String> {
    let mut courier_chunk = [0u8; COURIER_CHUNK_BYTES];
    loop {
        let Some(courier_target) = courier_chunk.get_mut(..courier_want(courier_state)) else {
            return Err("the reading outgrew its chunk".to_owned());
        };
        match courier_stream.read(courier_target) {
            Ok(0) => return Ok(()),
            Ok(courier_count) => {
                let Some(courier_reading) = courier_chunk.get(..courier_count) else {
                    return Err("the reading outgrew its chunk".to_owned());
                };
                if !courier_action(courier_state, courier_reading) {
                    return Ok(());
                }
            }
            Err(courier_failure) if courier_failure.kind() == ErrorKind::Interrupted => {}
            Err(courier_failure) => {
                return Err(format!("the stream could not be read: {courier_failure}"));
            }
        }
    }
}

fn courier_stream_retain<Reader: Read>(
    courier_stream: Reader,
    courier_bound_bytes: usize,
    courier_tail_flag: bool,
    courier_limit: Arc<AtomicBool>,
    mut courier_state: Arc<Mutex<CourierStream>>,
) {
    if let Err(courier_message) = courier_pipe_read(
        courier_stream,
        &mut courier_state,
        |courier_state| {
            if courier_tail_flag {
                return COURIER_CHUNK_BYTES;
            }
            let courier_length = courier_state
                .lock()
                .map(|courier_reading| courier_reading.courier_stream_bytes.len())
                .unwrap_or(courier_bound_bytes);
            courier_bound_bytes
                .saturating_sub(courier_length)
                .min(COURIER_CHUNK_BYTES)
                .max(1)
        },
        |courier_state, courier_slice| {
            let Ok(mut courier_reading) = courier_state.lock() else {
                return false;
            };
            if courier_tail_flag {
                super::courier_tail_append(
                    &mut courier_reading.courier_stream_bytes,
                    courier_slice,
                    courier_bound_bytes,
                );
                return true;
            }
            if courier_reading.courier_stream_bytes.len() == courier_bound_bytes {
                courier_limit.store(true, Ordering::SeqCst);
                courier_reading.courier_stream_limit = true;
                return false;
            }
            courier_reading
                .courier_stream_bytes
                .extend_from_slice(courier_slice);
            true
        },
    ) && let Ok(mut courier_reading) = courier_state.lock()
    {
        courier_reading.courier_stream_failure = Some(courier_message);
    }
}

pub(super) fn courier_stream_accept(
    courier_capture: CourierStreamCapture,
    courier_name: &str,
) -> (Option<CourierStream>, Option<String>) {
    let courier_cleanup = match courier_capture
        .courier_stream_signal
        .recv_timeout(Duration::from_millis(COURIER_PIPE_MILLISECONDS))
    {
        Ok(()) => None,
        Err(_) => Some(format!("{courier_name} pipe did not close after the run")),
    };
    let courier_reading = courier_capture
        .courier_stream_state
        .lock()
        .ok()
        .map(|mut courier_state| std::mem::take(&mut *courier_state));
    (courier_reading, courier_cleanup)
}
