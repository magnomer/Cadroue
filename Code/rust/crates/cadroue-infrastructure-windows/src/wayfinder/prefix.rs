#[derive(Debug, Eq, PartialEq)]
pub(super) struct WayfinderPrefix {
    pub(super) wayfinder_prefix_malformation: bool,
    pub(super) wayfinder_prefix_root: usize,
    pub(super) wayfinder_prefix_literal: bool,
}

pub(super) fn wayfinder_verbatim_read(wayfinder_path: &str) -> Option<(&'static str, &str)> {
    let wayfinder_bytes = wayfinder_path.as_bytes();
    if !wayfinder_bytes.starts_with(b"\\\\?\\") {
        return None;
    }
    if wayfinder_share_check(wayfinder_bytes) {
        return wayfinder_path
            .get(8..)
            .map(|wayfinder_rest| ("\\\\", wayfinder_rest));
    }
    if wayfinder_drive_check(wayfinder_bytes, 4) {
        return wayfinder_path
            .get(4..)
            .map(|wayfinder_rest| ("", wayfinder_rest));
    }
    None
}

pub(super) fn wayfinder_prefix_read(wayfinder_spelling: &str) -> WayfinderPrefix {
    let wayfinder_bytes = wayfinder_spelling.as_bytes();
    let wayfinder_leading_flag = wayfinder_separator_match(wayfinder_bytes, 0)
        && wayfinder_separator_match(wayfinder_bytes, 1);
    let wayfinder_verbatim_status = wayfinder_bytes.starts_with(b"\\\\?\\");
    let wayfinder_verbatim_share =
        wayfinder_verbatim_status && wayfinder_share_check(wayfinder_bytes);
    let wayfinder_device_namespace = wayfinder_leading_flag
        && wayfinder_bytes.get(2) == Some(&b'.')
        && wayfinder_separator_match(wayfinder_bytes, 3);
    let wayfinder_share_status =
        !wayfinder_verbatim_status && !wayfinder_device_namespace && wayfinder_leading_flag;
    let wayfinder_range_read =
        |wayfinder_server_offset: usize, wayfinder_terminator: fn(u8) -> bool| {
            let wayfinder_server_end = wayfinder_segment_scan(
                wayfinder_bytes,
                wayfinder_server_offset,
                wayfinder_terminator,
            );
            let wayfinder_share_offset = (wayfinder_server_end + 1).min(wayfinder_bytes.len());
            let wayfinder_share_end = wayfinder_segment_scan(
                wayfinder_bytes,
                wayfinder_share_offset,
                wayfinder_terminator,
            );
            (
                wayfinder_server_offset..wayfinder_server_end,
                wayfinder_share_offset..wayfinder_share_end,
            )
        };

    let (wayfinder_malformation, wayfinder_root) =
        if wayfinder_verbatim_share || wayfinder_share_status {
            let (wayfinder_server, wayfinder_share) = if wayfinder_verbatim_share {
                wayfinder_range_read(8, |wayfinder_byte| wayfinder_byte == b'\\')
            } else {
                wayfinder_range_read(2, wayfinder_separator_check)
            };
            (
                wayfinder_server.is_empty() || wayfinder_share.is_empty(),
                wayfinder_share.end,
            )
        } else if wayfinder_verbatim_status {
            let wayfinder_root = if wayfinder_drive_check(wayfinder_bytes, 4) {
                6
            } else {
                4
            };
            (false, wayfinder_root)
        } else if wayfinder_device_namespace {
            (false, 4)
        } else if wayfinder_drive_check(wayfinder_bytes, 0) {
            if wayfinder_separator_match(wayfinder_bytes, 2) {
                (false, 3)
            } else {
                (false, 2)
            }
        } else if wayfinder_separator_match(wayfinder_bytes, 0) {
            (false, 1)
        } else {
            (false, 0)
        };

    WayfinderPrefix {
        wayfinder_prefix_malformation: wayfinder_malformation,
        wayfinder_prefix_root: wayfinder_root,
        wayfinder_prefix_literal: wayfinder_verbatim_status,
    }
}

fn wayfinder_share_check(wayfinder_bytes: &[u8]) -> bool {
    wayfinder_bytes
        .get(4..7)
        .is_some_and(|wayfinder_tag| wayfinder_tag.eq_ignore_ascii_case(b"UNC"))
        && wayfinder_separator_match(wayfinder_bytes, 7)
}

fn wayfinder_separator_check(wayfinder_byte: u8) -> bool {
    matches!(wayfinder_byte, b'\\' | b'/')
}

fn wayfinder_separator_match(wayfinder_bytes: &[u8], wayfinder_index: usize) -> bool {
    wayfinder_bytes
        .get(wayfinder_index)
        .copied()
        .is_some_and(wayfinder_separator_check)
}

fn wayfinder_drive_check(wayfinder_bytes: &[u8], wayfinder_offset: usize) -> bool {
    wayfinder_bytes
        .get(wayfinder_offset)
        .is_some_and(u8::is_ascii_alphabetic)
        && wayfinder_bytes.get(wayfinder_offset + 1) == Some(&b':')
}

fn wayfinder_segment_scan(
    wayfinder_bytes: &[u8],
    wayfinder_offset: usize,
    wayfinder_terminator: fn(u8) -> bool,
) -> usize {
    let mut wayfinder_end = wayfinder_offset;
    while wayfinder_bytes
        .get(wayfinder_end)
        .is_some_and(|wayfinder_byte| !wayfinder_terminator(*wayfinder_byte))
    {
        wayfinder_end += 1;
    }
    wayfinder_end
}
