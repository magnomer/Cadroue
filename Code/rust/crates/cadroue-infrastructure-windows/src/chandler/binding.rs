use std::ffi::c_void;

#[link(name = "winhttp")]
unsafe extern "system" {
    pub(super) fn WinHttpOpen(
        chandler_agent: *const u16,
        chandler_access: u32,
        chandler_proxy: *const u16,
        chandler_bypass: *const u16,
        chandler_flags: u32,
    ) -> *mut c_void;

    pub(super) fn WinHttpCloseHandle(chandler_handle: *mut c_void) -> i32;

    pub(super) fn WinHttpSetTimeouts(
        chandler_handle: *mut c_void,
        chandler_resolve: i32,
        chandler_connect: i32,
        chandler_send: i32,
        chandler_receive: i32,
    ) -> i32;

    pub(super) fn WinHttpSetOption(
        chandler_handle: *mut c_void,
        chandler_option: u32,
        chandler_buffer: *const c_void,
        chandler_length: u32,
    ) -> i32;

    pub(super) fn WinHttpConnect(
        chandler_session: *mut c_void,
        chandler_server: *const u16,
        chandler_port: u16,
        chandler_reserved: u32,
    ) -> *mut c_void;

    pub(super) fn WinHttpOpenRequest(
        chandler_connect: *mut c_void,
        chandler_verb: *const u16,
        chandler_object: *const u16,
        chandler_version: *const u16,
        chandler_referrer: *const u16,
        chandler_accept: *const *const u16,
        chandler_flags: u32,
    ) -> *mut c_void;

    pub(super) fn WinHttpSendRequest(
        chandler_call: *mut c_void,
        chandler_headers: *const u16,
        chandler_headers_length: u32,
        chandler_optional: *mut c_void,
        chandler_optional_length: u32,
        chandler_total_length: u32,
        chandler_context: usize,
    ) -> i32;

    pub(super) fn WinHttpReceiveResponse(
        chandler_call: *mut c_void,
        chandler_reserved: *mut c_void,
    ) -> i32;

    pub(super) fn WinHttpQueryHeaders(
        chandler_call: *mut c_void,
        chandler_level: u32,
        chandler_name: *const u16,
        chandler_buffer: *mut c_void,
        chandler_length: *mut u32,
        chandler_index: *mut u32,
    ) -> i32;

    pub(super) fn WinHttpReadData(
        chandler_call: *mut c_void,
        chandler_buffer: *mut c_void,
        chandler_to_read: u32,
        chandler_read: *mut u32,
    ) -> i32;
}
