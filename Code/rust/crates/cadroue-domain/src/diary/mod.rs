pub mod contract;

use alloc::string::String;
use core::fmt::Write as _;

use crate::diary::contract::{DiaryContract, DiaryEntry, DiaryKind, DiaryRefusal};

const DIARY_RING_CAPACITY: usize = 5000;

pub struct DiaryEntrance;

impl DiaryContract for DiaryEntrance {
    fn diary_capacity_read() -> usize {
        DIARY_RING_CAPACITY
    }

    fn diary_kind_check(diary_kind: DiaryKind, diary_verbose_flag: bool) -> bool {
        match diary_kind {
            DiaryKind::DiaryKindInfo
            | DiaryKind::DiaryKindLoading
            | DiaryKind::DiaryKindCaution
            | DiaryKind::DiaryKindFault
            | DiaryKind::DiaryKindInteraction => true,
            DiaryKind::DiaryKindWork | DiaryKind::DiaryKindUi | DiaryKind::DiaryKindMedia => {
                diary_verbose_flag
            }
        }
    }

    fn diary_path_check(diary_path: &str) -> Result<(), DiaryRefusal> {
        if diary_path.trim().is_empty() || diary_path.contains('\0') {
            return Err(DiaryRefusal::DiaryRefusalPath);
        }
        Ok(())
    }

    fn diary_entry_format(diary_entry: &DiaryEntry) -> String {
        let mut diary_output = String::new();
        let diary_day_value = diary_entry.diary_entry_time % 86_400_000;
        let _ = write!(
            diary_output,
            "{:02}:{:02}:{:02}.{:03}  {:<11}  {}",
            diary_day_value / 3_600_000,
            (diary_day_value % 3_600_000) / 60_000,
            (diary_day_value % 60_000) / 1_000,
            diary_day_value % 1_000,
            diary_kind_format(diary_entry.diary_entry_kind),
            diary_entry.diary_entry_summary
        );
        if let Some(diary_span_value) = diary_entry.diary_entry_span {
            if diary_span_value >= 1000.0 {
                let _ = write!(diary_output, " — {:.2}s", diary_span_value / 1000.0);
            } else {
                let _ = write!(diary_output, " — {diary_span_value:.1}ms");
            }
        }
        diary_output.push('\n');
        if let Some(diary_detail_body) = diary_entry.diary_entry_detail.as_deref() {
            for diary_detail_line in diary_detail_body.lines() {
                if !diary_detail_line.trim().is_empty() {
                    let _ = writeln!(diary_output, "  {diary_detail_line}");
                }
            }
        }
        diary_output
    }
}

fn diary_kind_format(diary_kind: DiaryKind) -> &'static str {
    match diary_kind {
        DiaryKind::DiaryKindInfo => "Info",
        DiaryKind::DiaryKindLoading => "Loading",
        DiaryKind::DiaryKindCaution => "Warning",
        DiaryKind::DiaryKindFault => "Error",
        DiaryKind::DiaryKindInteraction => "Interaction",
        DiaryKind::DiaryKindWork => "Work",
        DiaryKind::DiaryKindUi => "UI",
        DiaryKind::DiaryKindMedia => "Media",
    }
}
