use alloc::string::String;
use alloc::vec::Vec;

pub(super) fn courier_tail_append(
    courier_bytes: &mut Vec<u8>,
    courier_slice: &[u8],
    courier_bound_bytes: usize,
) {
    if courier_bound_bytes == 0 {
        return;
    }
    let courier_total = courier_bytes.len().saturating_add(courier_slice.len());
    if courier_total <= courier_bound_bytes {
        courier_bytes.extend_from_slice(courier_slice);
        return;
    }
    if courier_slice.len() >= courier_bound_bytes {
        courier_bytes.clear();
        if let Some(courier_tail) = courier_slice.get(courier_slice.len() - courier_bound_bytes..) {
            courier_bytes.extend_from_slice(courier_tail);
        }
    } else {
        let courier_excess = courier_total - courier_bound_bytes;
        courier_bytes.drain(..courier_excess);
        courier_bytes.extend_from_slice(courier_slice);
    }
    let mut courier_offset = 0;
    while let Some(&courier_byte) = courier_bytes.get(courier_offset) {
        if (courier_byte & 0b1100_0000) != 0b1000_0000 {
            break;
        }
        courier_offset += 1;
    }
    if courier_offset > 0 {
        courier_bytes.drain(..courier_offset);
    }
}

const COURIER_LINE_LIMIT: usize = 65_536;

pub(super) struct CourierLine {
    courier_line_bytes: Vec<u8>,
}

impl CourierLine {
    pub(super) fn courier_line_create() -> Self {
        Self {
            courier_line_bytes: Vec::new(),
        }
    }

    pub(super) fn courier_line_append(&mut self, courier_bytes: &[u8]) -> Vec<String> {
        let mut courier_lines = Vec::new();
        let mut courier_remainder = courier_bytes;
        while let Some(courier_position) = courier_remainder
            .iter()
            .position(|&courier_byte| courier_byte == b'\n')
        {
            self.courier_bytes_append(
                courier_remainder
                    .get(..courier_position)
                    .unwrap_or_default(),
            );
            courier_lines.push(self.courier_line_read());
            courier_remainder = courier_remainder
                .get(courier_position.saturating_add(1)..)
                .unwrap_or_default();
        }
        self.courier_bytes_append(courier_remainder);
        courier_lines
    }

    fn courier_bytes_append(&mut self, courier_segment: &[u8]) {
        let courier_capacity = COURIER_LINE_LIMIT.saturating_sub(self.courier_line_bytes.len());
        let courier_count = courier_segment.len().min(courier_capacity);
        if let Some(courier_prefix) = courier_segment.get(..courier_count)
            && !courier_prefix.is_empty()
        {
            self.courier_line_bytes.extend_from_slice(courier_prefix);
        }
    }

    pub(super) fn courier_line_finish(&mut self) -> Option<String> {
        (!self.courier_line_bytes.is_empty()).then(|| self.courier_line_read())
    }

    fn courier_line_read(&mut self) -> String {
        let courier_slice = self
            .courier_line_bytes
            .strip_suffix(b"\r")
            .unwrap_or(&self.courier_line_bytes);
        let courier_line = String::from_utf8_lossy(courier_slice).into_owned();
        self.courier_line_bytes.clear();
        courier_line
    }
}

pub(super) struct CourierTail {
    job_tail_limit: usize,
    job_tail_bytes: Vec<u8>,
}

impl CourierTail {
    pub(super) fn courier_tail_create(job_tail_limit: usize) -> Self {
        CourierTail {
            job_tail_limit,
            job_tail_bytes: Vec::new(),
        }
    }

    pub(super) fn courier_tail_append(&mut self, job_bytes: &[u8]) {
        courier_tail_append(&mut self.job_tail_bytes, job_bytes, self.job_tail_limit);
    }

    pub(super) fn courier_tail_read(&self) -> String {
        String::from_utf8_lossy(&self.job_tail_bytes).into_owned()
    }
}
