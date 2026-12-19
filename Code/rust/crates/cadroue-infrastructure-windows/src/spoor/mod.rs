use cadroue_infrastructure::spoor::contract::{SpoorLevel, SpoorWorldPort};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn OutputDebugStringW(spoor_text: *const u16);
}

pub struct SpoorEntrance;

impl SpoorWorldPort for SpoorEntrance {
    fn spoor_record(
        &self,
        spoor_level: SpoorLevel,
        spoor_summary: &str,
        spoor_detail: Option<&str>,
    ) {
        let spoor_tag = match spoor_level {
            SpoorLevel::SpoorLevelInfo => "INFO",
            SpoorLevel::SpoorLevelCaution => "CAUTION",
            SpoorLevel::SpoorLevelFault => "FAULT",
        };
        let spoor_line = match spoor_detail {
            Some(spoor_detail_body) if !spoor_detail_body.is_empty() => {
                format!("[Cadroue][{spoor_tag}] {spoor_summary}: {spoor_detail_body}\n")
            }
            _ => format!("[Cadroue][{spoor_tag}] {spoor_summary}\n"),
        };
        let spoor_buffer: Vec<u16> = spoor_line.encode_utf16().chain([0]).collect();
        unsafe {
            OutputDebugStringW(spoor_buffer.as_ptr());
        }
    }
}
