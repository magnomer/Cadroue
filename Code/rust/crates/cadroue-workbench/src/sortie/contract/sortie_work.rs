use alloc::{string::String, sync::Arc, vec::Vec};

use super::{SortieCohortGroup, SortieGesture, SortieRefusal, SortieSkip, SortieTarget};
use crate::footage::contract::FootageStream;

pub type SortieWakePort = Arc<dyn Fn([u8; 16], u64, SortieWorkReceipt) + Send + Sync>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SortieStartRefusal {
    SortieStartOverlap,
    SortieStartSpawn,
    SortieStartExhaustion,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SortieStartState {
    SortieStartAcceptance {
        sortie_start_serial: u64,
        sortie_start_tab: [u8; 16],
        sortie_start_generation: u64,
    },
    SortieStartRejection {
        sortie_start_reason: SortieStartRefusal,
        sortie_start_serial: Option<u64>,
        sortie_start_tab: Option<[u8; 16]>,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SortieWorkEnding {
    SortieEndingCompletion,
    SortieEndingHalt,
    SortieEndingFailure,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SortieRowStatus {
    SortieRowAcceptance,
    SortieRowSkip(SortieSkip),
    SortieRowRefusal(SortieRefusal),
    SortieRowUncertainty,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SortieWorkRow {
    pub sortie_row_ordinal: usize,
    pub sortie_row_path: String,
    pub sortie_row_group: Option<Arc<str>>,
    pub sortie_row_status: SortieRowStatus,
    pub sortie_row_jobs: usize,
    pub sortie_row_reason: Option<SortieRefusal>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SortieWorkSummary {
    pub sortie_summary_serial: u64,
    pub sortie_summary_gesture: SortieGesture,
    pub sortie_summary_tab: [u8; 16],
    pub sortie_summary_jobs: usize,
    pub sortie_summary_omission: usize,
    pub sortie_summary_refusal: usize,
    pub sortie_summary_uncertainty: usize,
    pub sortie_summary_rows: usize,
    pub sortie_summary_ending: SortieWorkEnding,
    pub sortie_summary_reason: Option<SortieRefusal>,
    pub sortie_summary_ordinal: Option<usize>,
    pub sortie_summary_path: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SortieWorkPage {
    pub sortie_page_serial: u64,
    pub sortie_page_tab: [u8; 16],
    pub sortie_page_number: u64,
    pub sortie_page_count: u64,
    pub sortie_page_total: usize,
    pub sortie_page_rows: Vec<SortieWorkRow>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SortieReceiptState {
    SortieReceiptDiscovery {
        sortie_pending_serial: u64,
        sortie_pending_tab: [u8; 16],
        sortie_retained_serial: u64,
        sortie_retained_tab: [u8; 16],
    },
    SortieReceiptOperation {
        sortie_operation_serial: u64,
        sortie_operation_tab: [u8; 16],
    },
    SortieReceiptSupersession(u64),
    SortieReceiptSummary(SortieWorkSummary),
    SortieReceiptPage(SortieWorkPage),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SortiePendingNotice;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SortieWorkReceipt {
    pub sortie_receipt_summary: SortieWorkSummary,
    pub sortie_receipt_rows: Vec<SortieWorkRow>,
}

pub struct SortieCohortOrder<'sortie> {
    pub sortie_cohort_origin: [u8; 16],
    pub sortie_cohort_gesture: SortieGesture,
    pub sortie_cohort_groups: &'sortie [SortieCohortGroup],
    pub sortie_cohort_title: &'sortie str,
    pub sortie_cohort_relay: Option<(SortieTarget, [u8; 16])>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SortieTrack {
    pub sortie_track_index: u32,
    pub sortie_track_stream: FootageStream,
}
