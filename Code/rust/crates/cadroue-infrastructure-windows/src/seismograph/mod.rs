use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

use cadroue_infrastructure::seismograph::contract::{
    SeismographFault, SeismographOutput, SeismographTask, SeismographWorldPort,
};

const SEISMOGRAPH_CREATION_FLAG: u32 = 0x0800_0000;
const SEISMOGRAPH_SAMPLE_RATE: u64 = 8_000;
const SEISMOGRAPH_BUCKET_SAMPLES: usize = 80;
const SEISMOGRAPH_CHUNK_BYTES: usize = 4_096;

pub struct SeismographEntrance;

impl SeismographWorldPort for SeismographEntrance {
    fn seismograph_audio_read(
        &self,
        seismograph_task: &SeismographTask,
        seismograph_cancellation: &AtomicBool,
    ) -> Result<SeismographOutput, SeismographFault> {
        if seismograph_cancellation.load(Ordering::Relaxed) {
            return Err(SeismographFault::SeismographFaultCancellation);
        }
        let seismograph_executable =
            seismograph_binary_resolve(&seismograph_task.seismograph_task_folder);
        let mut seismograph_command = Command::new(seismograph_executable);
        let seismograph_flags = SEISMOGRAPH_CREATION_FLAG
            | seismograph_priority_resolve(&seismograph_task.seismograph_task_level);
        seismograph_command.creation_flags(seismograph_flags).args([
            "-v",
            "error",
            "-nostdin",
            "-i",
            &seismograph_task.seismograph_task_path,
        ]);
        if let Some(seismograph_graph) = &seismograph_task.seismograph_task_graph
            && !seismograph_graph.trim().is_empty()
        {
            seismograph_command.args(["-af", seismograph_graph]);
        }
        seismograph_command
            .args(["-ac", "1", "-ar", "8000", "-f", "s16le", "pipe:1"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut seismograph_child = seismograph_command.spawn().map_err(|seismograph_error| {
            SeismographFault::SeismographFaultFailure(format!(
                "ffmpeg spawn failed: {seismograph_error}"
            ))
        })?;

        let Some(mut seismograph_stdout) = seismograph_child.stdout.take() else {
            seismograph_child_stop(&mut seismograph_child);
            return Err(SeismographFault::SeismographFaultFailure(String::from(
                "ffmpeg stdout pipe unavailable",
            )));
        };

        let mut seismograph_peaks = Vec::new();
        let mut seismograph_buffer = [0u8; SEISMOGRAPH_CHUNK_BYTES];
        let mut seismograph_remainder: Option<u8> = None;
        let mut seismograph_bucket_max: u16 = 0;
        let mut seismograph_bucket_count: usize = 0;
        let mut seismograph_total_samples: u64 = 0;

        loop {
            if seismograph_cancellation.load(Ordering::Relaxed) {
                seismograph_child_stop(&mut seismograph_child);
                return Err(SeismographFault::SeismographFaultCancellation);
            }
            let seismograph_byte_count = match seismograph_stdout.read(&mut seismograph_buffer) {
                Ok(0) => break,
                Ok(seismograph_count) => seismograph_count,
                Err(seismograph_error) => {
                    seismograph_child_stop(&mut seismograph_child);
                    return Err(SeismographFault::SeismographFaultFailure(
                        seismograph_error.to_string(),
                    ));
                }
            };
            let seismograph_slice = seismograph_buffer
                .get(..seismograph_byte_count)
                .unwrap_or(&[]);
            seismograph_samples_apply(
                seismograph_slice,
                &mut seismograph_remainder,
                &mut seismograph_bucket_max,
                &mut seismograph_bucket_count,
                &mut seismograph_total_samples,
                &mut seismograph_peaks,
            );
        }

        if seismograph_bucket_count > 0 {
            seismograph_peaks.push(seismograph_peak_convert(seismograph_bucket_max));
        }

        let seismograph_status = seismograph_child.wait().map_err(|seismograph_error| {
            SeismographFault::SeismographFaultFailure(seismograph_error.to_string())
        })?;
        if !seismograph_status.success() {
            return Err(SeismographFault::SeismographFaultFailure(format!(
                "ffmpeg exited with status {seismograph_status}"
            )));
        }

        let seismograph_duration = if seismograph_task.seismograph_task_duration > 0 {
            seismograph_task.seismograph_task_duration
        } else {
            seismograph_total_samples
                .saturating_mul(1_000)
                .saturating_div(SEISMOGRAPH_SAMPLE_RATE)
        };

        Ok(SeismographOutput {
            seismograph_output_peak: seismograph_peaks,
            seismograph_output_duration: seismograph_duration,
        })
    }
}

fn seismograph_priority_resolve(seismograph_level: &str) -> u32 {
    if seismograph_level.eq_ignore_ascii_case("low") {
        0x0000_4000
    } else if seismograph_level.eq_ignore_ascii_case("high") {
        0x0000_8000
    } else {
        0x0000_0020
    }
}

fn seismograph_binary_resolve(seismograph_folder: &str) -> PathBuf {
    let seismograph_candidate = PathBuf::from(seismograph_folder).join("ffmpeg.exe");
    if seismograph_candidate.is_file() {
        seismograph_candidate
    } else {
        PathBuf::from("ffmpeg.exe")
    }
}

fn seismograph_child_stop(seismograph_child: &mut Child) {
    let _ = seismograph_child.kill();
    let _ = seismograph_child.wait();
}

fn seismograph_samples_apply(
    seismograph_bytes: &[u8],
    seismograph_remainder: &mut Option<u8>,
    seismograph_bucket_max: &mut u16,
    seismograph_bucket_count: &mut usize,
    seismograph_total_samples: &mut u64,
    seismograph_peaks: &mut Vec<u8>,
) {
    for &seismograph_byte in seismograph_bytes {
        let Some(seismograph_low_byte) = seismograph_remainder.take() else {
            *seismograph_remainder = Some(seismograph_byte);
            continue;
        };
        let seismograph_value =
            i16::from_le_bytes([seismograph_low_byte, seismograph_byte]).unsigned_abs();
        if seismograph_value > *seismograph_bucket_max {
            *seismograph_bucket_max = seismograph_value;
        }
        *seismograph_bucket_count += 1;
        *seismograph_total_samples = seismograph_total_samples.saturating_add(1);
        if *seismograph_bucket_count >= SEISMOGRAPH_BUCKET_SAMPLES {
            seismograph_peaks.push(seismograph_peak_convert(*seismograph_bucket_max));
            *seismograph_bucket_max = 0;
            *seismograph_bucket_count = 0;
        }
    }
}

fn seismograph_peak_convert(seismograph_amplitude: u16) -> u8 {
    u8::try_from(u32::from(seismograph_amplitude).saturating_mul(255) / 32_768).unwrap_or(255)
}
