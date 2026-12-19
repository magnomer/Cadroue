use std::fs;
use std::io::{ErrorKind, Read};
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use cadroue_infrastructure::chandler::contract::ChandlerWorldFailure;

use crate::chandler::storage;

const CHANDLER_CREATION_FLAG: u32 = 0x0800_0000;
const CHANDLER_POLL_INTERVAL: Duration = Duration::from_millis(50);

pub(super) fn chandler_source_clone(
    chandler_root: &Path,
    chandler_source: &Path,
    chandler_repository: &str,
    chandler_cancellation: &AtomicBool,
) -> Result<(), ChandlerWorldFailure> {
    if chandler_repository_check(chandler_source, chandler_cancellation)? {
        chandler_order_run(
            "git",
            &["reset", "--hard"],
            chandler_source,
            chandler_cancellation,
        )?;
        chandler_order_run(
            "git",
            &["pull", "--ff-only"],
            chandler_source,
            chandler_cancellation,
        )?;
        return Ok(());
    }
    storage::chandler_folder_remove(chandler_source)?;
    let chandler_source_value = chandler_source.to_string_lossy();
    chandler_order_run(
        "git",
        &[
            "clone",
            "--depth",
            "1",
            chandler_repository,
            chandler_source_value.as_ref(),
        ],
        chandler_root,
        chandler_cancellation,
    )
}

pub(super) fn chandler_source_build(
    chandler_source: &Path,
    chandler_project: &Path,
    chandler_cancellation: &AtomicBool,
) -> Result<(), ChandlerWorldFailure> {
    let chandler_project_value = chandler_project.to_string_lossy();
    chandler_order_run(
        "dotnet",
        &["build", chandler_project_value.as_ref(), "-c", "Release"],
        chandler_source,
        chandler_cancellation,
    )
}

pub(super) fn chandler_extract_run(
    chandler_archive: &Path,
    chandler_target: &Path,
    chandler_library_name: &str,
    chandler_cancellation: &AtomicBool,
) -> Result<(), ChandlerWorldFailure> {
    fs::create_dir_all(chandler_target).map_err(|chandler_error| {
        ChandlerWorldFailure::ChandlerWorldOccupancy(chandler_error.to_string())
    })?;
    let chandler_archive_value = chandler_archive.to_string_lossy();
    let chandler_target_value = chandler_target.to_string_lossy();
    chandler_order_run(
        "tar.exe",
        &[
            "-xf",
            chandler_archive_value.as_ref(),
            "-C",
            chandler_target_value.as_ref(),
            chandler_library_name,
        ],
        chandler_target,
        chandler_cancellation,
    )
}

fn chandler_repository_check(
    chandler_source: &Path,
    chandler_cancellation: &AtomicBool,
) -> Result<bool, ChandlerWorldFailure> {
    if !chandler_source.join(".git").is_dir() {
        return Ok(false);
    }
    match chandler_order_run(
        "git",
        &["rev-parse", "--is-inside-work-tree"],
        chandler_source,
        chandler_cancellation,
    ) {
        Ok(()) => Ok(true),
        Err(ChandlerWorldFailure::ChandlerWorldCancellation) => {
            Err(ChandlerWorldFailure::ChandlerWorldCancellation)
        }
        Err(_) => Ok(false),
    }
}

fn chandler_order_run(
    chandler_executable: &str,
    chandler_arguments: &[&str],
    chandler_folder: &Path,
    chandler_cancellation: &AtomicBool,
) -> Result<(), ChandlerWorldFailure> {
    if chandler_cancellation.load(Ordering::Acquire) {
        return Err(ChandlerWorldFailure::ChandlerWorldCancellation);
    }
    let mut chandler_child = Command::new(chandler_executable)
        .args(chandler_arguments)
        .current_dir(chandler_folder)
        .creation_flags(CHANDLER_CREATION_FLAG)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|chandler_error| {
            if chandler_error.kind() == ErrorKind::NotFound {
                ChandlerWorldFailure::ChandlerWorldDependency(format!(
                    "{chandler_executable} was not found."
                ))
            } else {
                ChandlerWorldFailure::ChandlerWorldDependency(format!(
                    "{chandler_executable} failed to start: {chandler_error}"
                ))
            }
        })?;

    let chandler_stdout = chandler_child.stdout.take();
    let chandler_stderr = chandler_child.stderr.take();
    let chandler_stdout_thread = thread::spawn(move || chandler_pipe_read(chandler_stdout));
    let chandler_stderr_thread = thread::spawn(move || chandler_pipe_read(chandler_stderr));

    let chandler_status = loop {
        if chandler_cancellation.load(Ordering::Acquire) {
            let _ = chandler_child.kill();
            let _ = chandler_child.wait();
            let _ = chandler_stdout_thread.join();
            let _ = chandler_stderr_thread.join();
            return Err(ChandlerWorldFailure::ChandlerWorldCancellation);
        }
        match chandler_child.try_wait() {
            Ok(Some(chandler_exit)) => break chandler_exit,
            Ok(None) => thread::sleep(CHANDLER_POLL_INTERVAL),
            Err(chandler_error) => {
                let _ = chandler_child.kill();
                let _ = chandler_child.wait();
                let _ = chandler_stdout_thread.join();
                let _ = chandler_stderr_thread.join();
                return Err(ChandlerWorldFailure::ChandlerWorldDependency(format!(
                    "{chandler_executable} wait failed: {chandler_error}"
                )));
            }
        }
    };

    let chandler_output = chandler_stdout_thread.join().unwrap_or_default();
    let chandler_stderr_value = chandler_stderr_thread.join().unwrap_or_default();
    if chandler_status.success() {
        return Ok(());
    }
    let chandler_code = chandler_status.code().unwrap_or(-1);
    Err(ChandlerWorldFailure::ChandlerWorldDependency(format!(
        "{chandler_executable} failed with exit code {chandler_code}.\n\
         {chandler_output}\n{chandler_stderr_value}"
    )))
}

fn chandler_pipe_read<Item: Read>(chandler_pipe: Option<Item>) -> String {
    let Some(mut chandler_reader) = chandler_pipe else {
        return String::new();
    };
    let mut chandler_bytes = Vec::new();
    let _ = chandler_reader.read_to_end(&mut chandler_bytes);
    String::from_utf8_lossy(&chandler_bytes).into_owned()
}
