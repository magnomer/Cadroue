use std::ffi::c_void;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};

use cadroue_infrastructure::chandler::contract::ChandlerWorldFailure;

use crate::chandler::binding::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders,
    WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption,
    WinHttpSetTimeouts,
};

const CHANDLER_USER_AGENT: &str = "Cadroue";
const CHANDLER_PLAIN_PORT: u16 = 80;
const CHANDLER_SECURE_PORT: u16 = 443;
const CHANDLER_AUTOMATIC_PROXY: u32 = 4;
const CHANDLER_DEFAULT_PROXY: u32 = 0;
const CHANDLER_SECURE_FLAG: u32 = 0x0080_0000;
const CHANDLER_REDIRECT_OPTION: u32 = 88;
const CHANDLER_REDIRECT_POLICY: u32 = 2;
const CHANDLER_QUERY_STATUS: u32 = 19;
const CHANDLER_QUERY_LENGTH: u32 = 5;
const CHANDLER_QUERY_NUMBER: u32 = 0x2000_0000;
const CHANDLER_RESOLVE_TIMEOUT: i32 = 30_000;
const CHANDLER_CONNECT_TIMEOUT: i32 = 30_000;
const CHANDLER_SEND_TIMEOUT: i32 = 60_000;
const CHANDLER_RECEIVE_TIMEOUT: i32 = 300_000;
const CHANDLER_CHUNK_SIZE: usize = 65_536;

struct ChandlerGuard(*mut c_void);

impl Drop for ChandlerGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                WinHttpCloseHandle(self.0);
            }
        }
    }
}

struct ChandlerAddress {
    chandler_secure_flag: bool,
    chandler_host: String,
    chandler_port: u16,
    chandler_path: String,
}

pub(super) fn chandler_release_read(
    chandler_address: &str,
    chandler_cancellation: &AtomicBool,
) -> Result<Vec<u8>, ChandlerWorldFailure> {
    let (_chandler_session, _chandler_connection, chandler_stream, _) =
        chandler_stream_open(chandler_address, chandler_cancellation)?;
    let mut chandler_bytes = Vec::new();
    let mut chandler_buffer = vec![0u8; CHANDLER_CHUNK_SIZE];
    loop {
        chandler_cancellation_check(chandler_cancellation)?;
        let chandler_count = chandler_chunk_read(chandler_stream.0, &mut chandler_buffer)?;
        if chandler_count == 0 {
            break;
        }
        if let Some(chandler_slice) = chandler_buffer.get(..chandler_count) {
            chandler_bytes.extend_from_slice(chandler_slice);
        }
    }
    Ok(chandler_bytes)
}

pub(super) fn chandler_download_run(
    chandler_address: &str,
    chandler_target: &Path,
    chandler_progress: &dyn Fn(u64, Option<u64>),
    chandler_cancellation: &AtomicBool,
) -> Result<(), ChandlerWorldFailure> {
    if let Some(chandler_parent) = chandler_target.parent()
        && !chandler_parent.as_os_str().is_empty()
    {
        fs::create_dir_all(chandler_parent).map_err(|chandler_error| {
            ChandlerWorldFailure::ChandlerWorldOccupancy(chandler_error.to_string())
        })?;
    }
    let (_chandler_session, _chandler_connection, chandler_stream, chandler_total) =
        chandler_stream_open(chandler_address, chandler_cancellation)?;
    let mut chandler_file = File::create(chandler_target).map_err(|chandler_error| {
        ChandlerWorldFailure::ChandlerWorldOccupancy(chandler_error.to_string())
    })?;
    let mut chandler_buffer = vec![0u8; CHANDLER_CHUNK_SIZE];
    let mut chandler_received_bytes = 0u64;
    loop {
        chandler_cancellation_check(chandler_cancellation)?;
        let chandler_count = chandler_chunk_read(chandler_stream.0, &mut chandler_buffer)?;
        if chandler_count == 0 {
            break;
        }
        if let Some(chandler_slice) = chandler_buffer.get(..chandler_count) {
            chandler_file
                .write_all(chandler_slice)
                .map_err(|chandler_error| {
                    ChandlerWorldFailure::ChandlerWorldOccupancy(chandler_error.to_string())
                })?;
        }
        chandler_received_bytes += chandler_count as u64;
        chandler_progress(chandler_received_bytes, chandler_total);
    }
    chandler_file.flush().map_err(|chandler_error| {
        ChandlerWorldFailure::ChandlerWorldOccupancy(chandler_error.to_string())
    })
}

fn chandler_stream_open(
    chandler_address: &str,
    chandler_cancellation: &AtomicBool,
) -> Result<(ChandlerGuard, ChandlerGuard, ChandlerGuard, Option<u64>), ChandlerWorldFailure> {
    chandler_cancellation_check(chandler_cancellation)?;
    let chandler_parsed_address = chandler_address_parse(chandler_address)?;
    let chandler_agent = chandler_wide_format(CHANDLER_USER_AGENT);
    let mut chandler_client_pointer = unsafe {
        WinHttpOpen(
            chandler_agent.as_ptr(),
            CHANDLER_AUTOMATIC_PROXY,
            ptr::null(),
            ptr::null(),
            0,
        )
    };
    if chandler_client_pointer.is_null() {
        chandler_client_pointer = unsafe {
            WinHttpOpen(
                chandler_agent.as_ptr(),
                CHANDLER_DEFAULT_PROXY,
                ptr::null(),
                ptr::null(),
                0,
            )
        };
    }
    if chandler_client_pointer.is_null() {
        return Err(chandler_failure_read("WinHttpOpen failed"));
    }
    let chandler_session = ChandlerGuard(chandler_client_pointer);
    unsafe {
        WinHttpSetTimeouts(
            chandler_session.0,
            CHANDLER_RESOLVE_TIMEOUT,
            CHANDLER_CONNECT_TIMEOUT,
            CHANDLER_SEND_TIMEOUT,
            CHANDLER_RECEIVE_TIMEOUT,
        );
    }
    let chandler_redirect_value = CHANDLER_REDIRECT_POLICY;
    unsafe {
        WinHttpSetOption(
            chandler_session.0,
            CHANDLER_REDIRECT_OPTION,
            (&raw const chandler_redirect_value).cast::<c_void>(),
            core::mem::size_of::<u32>() as u32,
        );
    }

    let chandler_host = chandler_wide_format(&chandler_parsed_address.chandler_host);
    let chandler_connection_pointer = unsafe {
        WinHttpConnect(
            chandler_session.0,
            chandler_host.as_ptr(),
            chandler_parsed_address.chandler_port,
            0,
        )
    };
    if chandler_connection_pointer.is_null() {
        return Err(chandler_failure_read("WinHttpConnect failed"));
    }
    let chandler_connection = ChandlerGuard(chandler_connection_pointer);

    let chandler_verb = chandler_wide_format("GET");
    let chandler_path = chandler_wide_format(&chandler_parsed_address.chandler_path);
    let chandler_flags = if chandler_parsed_address.chandler_secure_flag {
        CHANDLER_SECURE_FLAG
    } else {
        0
    };
    let chandler_stream_pointer = unsafe {
        WinHttpOpenRequest(
            chandler_connection.0,
            chandler_verb.as_ptr(),
            chandler_path.as_ptr(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            chandler_flags,
        )
    };
    if chandler_stream_pointer.is_null() {
        return Err(chandler_failure_read("WinHttpOpenRequest failed"));
    }
    let chandler_stream = ChandlerGuard(chandler_stream_pointer);
    unsafe {
        WinHttpSetOption(
            chandler_stream.0,
            CHANDLER_REDIRECT_OPTION,
            (&raw const chandler_redirect_value).cast::<c_void>(),
            core::mem::size_of::<u32>() as u32,
        );
    }

    chandler_cancellation_check(chandler_cancellation)?;
    let chandler_sent_flag =
        unsafe { WinHttpSendRequest(chandler_stream.0, ptr::null(), 0, ptr::null_mut(), 0, 0, 0) };
    if chandler_sent_flag == 0 {
        return Err(chandler_failure_read("WinHttpSendRequest failed"));
    }
    chandler_cancellation_check(chandler_cancellation)?;
    let chandler_received_flag =
        unsafe { WinHttpReceiveResponse(chandler_stream.0, ptr::null_mut()) };
    if chandler_received_flag == 0 {
        return Err(chandler_failure_read("WinHttpReceiveResponse failed"));
    }

    let chandler_status = chandler_status_read(chandler_stream.0)?;
    if !(200..300).contains(&chandler_status) {
        return Err(ChandlerWorldFailure::ChandlerWorldTransfer(format!(
            "HTTP request returned status {chandler_status}."
        )));
    }
    let chandler_total = chandler_length_read(chandler_stream.0);
    Ok((
        chandler_session,
        chandler_connection,
        chandler_stream,
        chandler_total,
    ))
}

fn chandler_status_read(chandler_stream: *mut c_void) -> Result<u32, ChandlerWorldFailure> {
    let mut chandler_status = 0u32;
    let mut chandler_size = core::mem::size_of::<u32>() as u32;
    let chandler_result_flag = unsafe {
        WinHttpQueryHeaders(
            chandler_stream,
            CHANDLER_QUERY_STATUS | CHANDLER_QUERY_NUMBER,
            ptr::null(),
            (&raw mut chandler_status).cast::<c_void>(),
            &raw mut chandler_size,
            ptr::null_mut(),
        )
    };
    if chandler_result_flag == 0 {
        return Err(chandler_failure_read("WinHttpQueryHeaders status failed"));
    }
    Ok(chandler_status)
}

fn chandler_length_read(chandler_stream: *mut c_void) -> Option<u64> {
    let mut chandler_wide_buffer = [0u16; 64];
    let mut chandler_size = (chandler_wide_buffer.len() * core::mem::size_of::<u16>()) as u32;
    let chandler_result_flag = unsafe {
        WinHttpQueryHeaders(
            chandler_stream,
            CHANDLER_QUERY_LENGTH,
            ptr::null(),
            chandler_wide_buffer.as_mut_ptr().cast::<c_void>(),
            &raw mut chandler_size,
            ptr::null_mut(),
        )
    };
    if chandler_result_flag == 0 {
        return None;
    }
    let chandler_units = (chandler_size as usize)
        .checked_div(core::mem::size_of::<u16>())
        .unwrap_or(0);
    let chandler_slice =
        chandler_wide_buffer.get(..chandler_units.min(chandler_wide_buffer.len()))?;
    String::from_utf16(chandler_slice)
        .ok()
        .and_then(|chandler_content| chandler_content.trim().parse::<u64>().ok())
}

fn chandler_chunk_read(
    chandler_stream: *mut c_void,
    chandler_buffer: &mut [u8],
) -> Result<usize, ChandlerWorldFailure> {
    let mut chandler_read_count = 0u32;
    let chandler_result_flag = unsafe {
        WinHttpReadData(
            chandler_stream,
            chandler_buffer.as_mut_ptr().cast::<c_void>(),
            chandler_buffer.len() as u32,
            &raw mut chandler_read_count,
        )
    };
    if chandler_result_flag == 0 {
        return Err(chandler_failure_read("WinHttpReadData failed"));
    }
    Ok(chandler_read_count as usize)
}

fn chandler_address_parse(chandler_address: &str) -> Result<ChandlerAddress, ChandlerWorldFailure> {
    let (chandler_secure_flag, chandler_rest, chandler_default_port) =
        if let Some(chandler_tail) = chandler_address.strip_prefix("https://") {
            (true, chandler_tail, CHANDLER_SECURE_PORT)
        } else if let Some(chandler_tail) = chandler_address.strip_prefix("http://") {
            (false, chandler_tail, CHANDLER_PLAIN_PORT)
        } else {
            return Err(ChandlerWorldFailure::ChandlerWorldTransfer(String::from(
                "Unsupported transfer address scheme.",
            )));
        };
    let (chandler_authority, chandler_path) = match chandler_rest.split_once('/') {
        Some((chandler_head, chandler_tail)) => (chandler_head, format!("/{chandler_tail}")),
        None => (chandler_rest, String::from("/")),
    };
    let (chandler_host, chandler_port) = match chandler_authority.rsplit_once(':') {
        Some((chandler_name, chandler_port_value)) => {
            let chandler_port_number = chandler_port_value.parse::<u16>().map_err(|_| {
                ChandlerWorldFailure::ChandlerWorldTransfer(String::from("Invalid transfer port."))
            })?;
            (String::from(chandler_name), chandler_port_number)
        }
        None => (String::from(chandler_authority), chandler_default_port),
    };
    if chandler_host.is_empty() {
        return Err(ChandlerWorldFailure::ChandlerWorldTransfer(String::from(
            "Empty transfer host.",
        )));
    }
    Ok(ChandlerAddress {
        chandler_secure_flag,
        chandler_host,
        chandler_port,
        chandler_path,
    })
}

fn chandler_wide_format(chandler_content: &str) -> Vec<u16> {
    chandler_content.encode_utf16().chain([0]).collect()
}

fn chandler_cancellation_check(
    chandler_cancellation: &AtomicBool,
) -> Result<(), ChandlerWorldFailure> {
    if chandler_cancellation.load(Ordering::Acquire) {
        Err(ChandlerWorldFailure::ChandlerWorldCancellation)
    } else {
        Ok(())
    }
}

fn chandler_failure_read(chandler_label: &str) -> ChandlerWorldFailure {
    let chandler_error = std::io::Error::last_os_error();
    ChandlerWorldFailure::ChandlerWorldTransfer(format!("{chandler_label}: {chandler_error}"))
}
