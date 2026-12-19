use std::ffi::c_void;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Child;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use cadroue_infrastructure::courier;
use cadroue_infrastructure::courier::contract::{
    COURIER_SLICE_MILLISECONDS, CourierAnswer, CourierAttemptPort, CourierEnd, CourierEvidence,
    CourierExecutableEvidence, CourierExecutableFailure, CourierExecutableOrder,
    CourierExecutablePort, CourierOrder, CourierStreamEnd, CourierStreamEvidence,
    CourierStreamOrder, CourierStreamPort, CourierStreamSink,
};

mod channel;
mod child;
mod stream;
mod tool;

use child::{COURIER_CREATION_FLAG, courier_child_stop, courier_status_read};
use stream::{courier_stream_accept, courier_stream_start};

const COURIER_SUSPENDED_FLAG: u32 = 4;
const COURIER_THREAD_SNAPSHOT: u32 = 4;
const COURIER_RESUME_ACCESS: u32 = 2;

#[repr(C)]
#[derive(Default)]
struct CourierThreadEntry {
    courier_entry_size: u32,
    courier_entry_usage: u32,
    courier_entry_thread: u32,
    courier_entry_owner: u32,
    courier_entry_priority: [i32; 2],
    courier_entry_flags: u32,
}

#[link(name = "Kernel32")]
unsafe extern "system" {
    fn CreateToolhelp32Snapshot(flags: u32, process: u32) -> usize;
    fn OpenThread(access: u32, inheritance: i32, thread: u32) -> *mut c_void;
    fn ResumeThread(thread: *mut c_void) -> u32;
    fn Thread32First(snapshot: *mut c_void, entry: *mut CourierThreadEntry) -> i32;
    fn Thread32Next(snapshot: *mut c_void, entry: *mut CourierThreadEntry) -> i32;
}

pub struct CourierEntrance;

impl CourierExecutablePort for CourierEntrance {
    fn courier_executable_prepare(
        &self,
        courier_program: &str,
        courier_cancellation: &dyn Fn() -> bool,
    ) -> Result<CourierExecutableEvidence, CourierExecutableFailure> {
        let courier_target = courier::CourierEntrance::<CourierEntrance>::courier_executable_parse(
            courier_program,
            &[],
        )
        .map_err(CourierExecutableFailure::CourierExecutableUnavailability)?;
        let courier_lease =
            tool::courier_executable_prepare(&courier_target, courier_cancellation)?;
        let courier_target_path = courier_lease.courier_target_path.clone();
        let courier_target_fingerprint = courier_lease.courier_target_fingerprint.clone();
        Ok(CourierExecutableEvidence {
            courier_executable_fingerprint: courier_lease.courier_target_fingerprint.clone(),
            courier_executable_validation: Box::new(
                move |courier_program, courier_cancellation| {
                    let courier_target =
                        courier::CourierEntrance::<CourierEntrance>::courier_executable_parse(
                            courier_program,
                            &[],
                        )
                        .map_err(CourierExecutableFailure::CourierExecutableUnavailability)?;
                    tool::courier_executable_validate(
                        &courier_target,
                        Path::new(&courier_target_path),
                        &courier_target_fingerprint,
                        courier_cancellation,
                    )
                },
            ),
            courier_executable_operation: Box::new(move |courier_order, courier_cancellation| {
                courier_executable_run(&courier_lease, courier_order, courier_cancellation)
            }),
        })
    }
}

impl CourierAttemptPort for CourierEntrance {
    fn courier_attempt_run(
        &self,
        courier_order: &CourierOrder,
        courier_cancellation: &dyn Fn() -> bool,
    ) -> CourierAnswer {
        courier_order_run(courier_order, courier_cancellation, None)
    }
}

impl CourierStreamPort for CourierEntrance {
    fn courier_stream_run(
        &self,
        courier_order: &CourierStreamOrder,
        courier_sink: &mut CourierStreamSink<'_>,
        courier_cancellation: &dyn Fn() -> bool,
    ) -> CourierStreamEvidence {
        let courier_executable = match courier_executable_resolve(
            &courier_order.courier_stream_executable,
            &courier_order.courier_stream_arguments,
        ) {
            Ok(courier_path) => courier_path,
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
        channel::courier_channel_run(
            courier_child_start(
                &courier_executable,
                &courier_order.courier_stream_arguments,
                COURIER_CREATION_FLAG
                    | courier_priority_resolve(&courier_order.courier_stream_level),
            ),
            courier_order,
            courier_sink,
            courier_cancellation,
        )
    }
}

fn courier_tail_append(
    courier_bytes: &mut Vec<u8>,
    courier_slice: &[u8],
    courier_bound_bytes: usize,
) {
    courier::CourierEntrance::<CourierEntrance>::courier_tail_append(
        courier_bytes,
        courier_slice,
        courier_bound_bytes,
    );
}

fn courier_executable_resolve(
    courier_executable_path: &str,
    courier_arguments: &[String],
) -> Result<String, String> {
    let courier_target = courier::CourierEntrance::<CourierEntrance>::courier_executable_parse(
        courier_executable_path,
        courier_arguments,
    )?;
    tool::courier_executable_find(&courier_target)
        .map(|courier_path| courier_path.to_string_lossy().into_owned())
        .map_err(|courier_failure| courier_failure.to_string())
}

fn courier_executable_run(
    courier_lease: &tool::CourierLease,
    courier_order: CourierExecutableOrder,
    courier_cancellation: &dyn Fn() -> bool,
) -> CourierAnswer {
    if courier_cancellation() {
        return CourierAnswer::CourierAnswerCancellation;
    }
    if let Err(courier_message) = tool::courier_target_check(courier_lease) {
        return CourierAnswer::CourierAnswerUnavailability(courier_message);
    }
    courier_order_run(
        &tool::courier_order_read(courier_lease, courier_order),
        courier_cancellation,
        Some(&|courier_child: &Child| tool::courier_child_confirm(courier_child, courier_lease)),
    )
}

type CourierConfirmation<'confirmation> =
    Option<&'confirmation dyn Fn(&Child) -> Result<(), String>>;

fn courier_order_run(
    courier_order: &CourierOrder,
    courier_cancellation: &dyn Fn() -> bool,
    courier_confirmation: CourierConfirmation,
) -> CourierAnswer {
    let courier_executable = match courier_executable_resolve(
        &courier_order.courier_order_executable,
        &courier_order.courier_order_arguments,
    ) {
        Ok(courier_path) => courier_path,
        Err(courier_message) => {
            return CourierAnswer::CourierAnswerUnavailability(courier_message);
        }
    };
    courier::CourierEntrance::<CourierEntrance>::courier_answer_read(
        courier_contact_run(
            &courier_executable,
            courier_order,
            courier_cancellation,
            courier_confirmation,
        ),
        (
            courier_order.courier_order_deadline,
            courier_order.courier_order_output,
            courier_order.courier_order_diagnostic,
        ),
    )
}

fn courier_contact_run(
    courier_executable: &str,
    courier_order: &CourierOrder,
    courier_cancellation: &dyn Fn() -> bool,
    courier_confirmation: CourierConfirmation,
) -> CourierEvidence {
    let courier_start_moment = Instant::now();
    let courier_limit = Arc::new(AtomicBool::new(false));
    let courier_flags = if courier_confirmation.is_some() {
        COURIER_CREATION_FLAG | COURIER_SUSPENDED_FLAG
    } else {
        COURIER_CREATION_FLAG
    };
    let mut courier_child = match courier_child_start(
        courier_executable,
        &courier_order.courier_order_arguments,
        courier_flags,
    ) {
        Ok(courier_child) => courier_child,
        Err(courier_message) => {
            return courier::CourierEntrance::<CourierEntrance>::courier_evidence_create(
                CourierEnd::CourierEndRefusal(courier_message),
            );
        }
    };
    if let Some(courier_confirmation) = courier_confirmation
        && let Err(courier_message) = courier_confirmation(&courier_child)
            .and_then(|()| courier_thread_resume(&courier_child))
    {
        return CourierEvidence {
            courier_evidence_cleanup: courier_child_stop(&mut courier_child),
            ..courier::CourierEntrance::<CourierEntrance>::courier_evidence_create(
                CourierEnd::CourierEndRefusal(courier_message),
            )
        };
    }
    let courier_output = courier_stream_start(
        courier_child.stdout.take(),
        courier_order.courier_order_output,
        false,
        Arc::clone(&courier_limit),
    );
    let courier_diagnostic_stream = courier_stream_start(
        courier_child.stderr.take(),
        courier_order.courier_order_diagnostic,
        courier_order.courier_order_tail,
        Arc::clone(&courier_limit),
    );
    let courier_end = courier_child_check(
        &mut courier_child,
        &courier_start_moment,
        courier_order,
        courier_cancellation,
        &courier_limit,
    );
    let mut courier_cleanup: Vec<String> = Vec::new();
    if !matches!(courier_end, CourierEnd::CourierEndExit(_)) {
        courier_cleanup.extend(courier_child_stop(&mut courier_child));
    }
    let (courier_output, courier_output_cleanup) =
        courier_stream_accept(courier_output, "the standard output");
    let (courier_diagnostic_stream, courier_diagnostic_cleanup) =
        courier_stream_accept(courier_diagnostic_stream, "the standard error");
    courier_cleanup.extend(courier_output_cleanup);
    courier_cleanup.extend(courier_diagnostic_cleanup);
    CourierEvidence {
        courier_evidence_end: courier_end,
        courier_evidence_cleanup: (!courier_cleanup.is_empty()).then(|| courier_cleanup.join("; ")),
        courier_evidence_output: courier_output,
        courier_evidence_diagnostic: courier_diagnostic_stream,
    }
}

fn courier_thread_resume(courier_child: &Child) -> Result<(), String> {
    let courier_failure_format =
        |courier_message: &str| format!("{courier_message}: {}", std::io::Error::last_os_error());
    let courier_snapshot = unsafe { CreateToolhelp32Snapshot(COURIER_THREAD_SNAPSHOT, 0) };
    if courier_snapshot == 0 || courier_snapshot == usize::MAX {
        return Err(courier_failure_format(
            "the started threads could not be listed",
        ));
    }
    let courier_snapshot = unsafe { OwnedHandle::from_raw_handle(courier_snapshot as *mut c_void) };
    let mut courier_entry = CourierThreadEntry {
        courier_entry_size: size_of::<CourierThreadEntry>() as u32,
        ..CourierThreadEntry::default()
    };
    let mut courier_threads = Vec::new();
    let mut courier_status =
        unsafe { Thread32First(courier_snapshot.as_raw_handle(), &mut courier_entry) };
    while courier_status != 0 {
        if courier_entry.courier_entry_owner == courier_child.id() {
            courier_threads.push(courier_entry.courier_entry_thread);
        }
        courier_status =
            unsafe { Thread32Next(courier_snapshot.as_raw_handle(), &mut courier_entry) };
    }
    let [courier_thread] = *courier_threads.as_slice() else {
        return Err(format!(
            "the started process holds {} threads instead of one",
            courier_threads.len()
        ));
    };
    let courier_thread_object = unsafe { OpenThread(COURIER_RESUME_ACCESS, 0, courier_thread) };
    if courier_thread_object.is_null() {
        return Err(courier_failure_format(
            "the started thread could not be opened",
        ));
    }
    let courier_thread_object = unsafe { OwnedHandle::from_raw_handle(courier_thread_object) };
    match unsafe { ResumeThread(courier_thread_object.as_raw_handle()) } {
        1 => Ok(()),
        u32::MAX => Err(courier_failure_format(
            "the started thread could not be resumed",
        )),
        courier_count => Err(format!(
            "the started thread held suspend count {courier_count} instead of one"
        )),
    }
}

fn courier_child_check(
    courier_child: &mut Child,
    courier_start_moment: &Instant,
    courier_order: &CourierOrder,
    courier_cancellation: &dyn Fn() -> bool,
    courier_limit: &AtomicBool,
) -> CourierEnd {
    let courier_slice = Duration::from_millis(COURIER_SLICE_MILLISECONDS);
    loop {
        if courier_cancellation() {
            return CourierEnd::CourierEndStoppage;
        }
        if courier_limit.load(Ordering::SeqCst) {
            return CourierEnd::CourierEndLimit;
        }
        if let Some(courier_result) = courier_status_read(courier_child) {
            return match courier_result {
                Ok(courier_code) => CourierEnd::CourierEndExit(courier_code),
                Err(courier_message) => CourierEnd::CourierEndUncertainty(courier_message),
            };
        }
        if courier_start_moment.elapsed().as_millis()
            >= u128::from(courier_order.courier_order_deadline)
        {
            return CourierEnd::CourierEndDeadline;
        }
        thread::sleep(courier_slice);
    }
}

fn courier_priority_resolve(courier_level: &str) -> u32 {
    if courier_level.eq_ignore_ascii_case("low") {
        0x0000_4000
    } else if courier_level.eq_ignore_ascii_case("high") {
        0x0000_8000
    } else {
        0x0000_0020
    }
}

fn courier_child_start(
    courier_executable: &str,
    courier_arguments: &[String],
    courier_flags: u32,
) -> Result<Child, String> {
    Command::new(courier_executable)
        .creation_flags(courier_flags)
        .args(courier_arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|courier_failure| format!("the process did not start: {courier_failure}"))
}
