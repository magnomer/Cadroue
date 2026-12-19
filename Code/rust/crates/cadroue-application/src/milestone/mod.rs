pub mod contract;

use alloc::{boxed::Box, string::String, sync::Arc, vec::Vec};
use core::sync::atomic::{AtomicBool, Ordering};

use cadroue_domain::cache::contract::{CacheBundle, CacheFailure, CacheStamp};
use cadroue_domain::notary::contract::{NotaryRefusal, NotarySource, NotarySpanReading};
use cadroue_domain::spoor::contract::SpoorSeverity;
use cadroue_domain::supply::DomainSupply;

use crate::marshal::MarshalEntrance;
use crate::marshal::contract::{MarshalContract as _, MarshalStatus, MarshalToken, MarshalWake};

use self::contract::{
    MilestoneBundle, MilestoneContract, MilestoneOrder, MilestoneRefusal, MilestoneReport,
    MilestoneSeverity, MilestoneSpanOrder, MilestoneSpanReply, MilestoneStamp,
};

const MILESTONE_NANOSECOND_FACTOR: u64 = 1_000_000;
const MILESTONE_NANOSECOND_ROUNDING: u64 = 500_000;

#[derive(Clone)]
pub struct MilestoneEntrance {
    milestone_entrance_supply: Arc<DomainSupply>,
    marshal_entrance: MarshalEntrance,
}

impl MilestoneEntrance {
    pub(crate) fn milestone_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        let marshal_entrance = MarshalEntrance::marshal_entrance_create(Arc::clone(&domain_supply));
        MilestoneEntrance {
            milestone_entrance_supply: domain_supply,
            marshal_entrance,
        }
    }
}

impl MilestoneContract for MilestoneEntrance {
    fn milestone_work_start(
        &self,
        milestone_order: MilestoneOrder,
        milestone_wake: Option<MarshalWake<MilestoneReport>>,
    ) -> Result<MarshalToken, String> {
        let milestone_entrance = self.clone();
        let milestone_cancellation = Arc::new(AtomicBool::new(false));
        self.marshal_entrance.marshal_task_start(
            milestone_cancellation,
            move |milestone_flag| {
                milestone_order_run(&milestone_entrance, milestone_order, milestone_flag)
            },
            milestone_wake,
        )
    }

    fn milestone_work_cancel(&self, milestone_token: MarshalToken) -> MarshalStatus {
        self.marshal_entrance.marshal_task_cancel(milestone_token)
    }

    fn milestone_work_clear(&self, milestone_token: MarshalToken) -> MarshalStatus {
        self.marshal_entrance.marshal_task_clear(milestone_token)
    }

    fn milestone_drain_run(
        &self,
        milestone_token_list: &[MarshalToken],
        milestone_timeout: u64,
    ) -> Vec<MarshalStatus> {
        self.marshal_entrance
            .marshal_drain_run(milestone_token_list, milestone_timeout)
    }

    fn milestone_notice_record(
        &self,
        milestone_severity: MilestoneSeverity,
        milestone_summary: &str,
        milestone_detail: Option<&str>,
    ) {
        let spoor_severity = match milestone_severity {
            MilestoneSeverity::MilestoneSeverityInfo => SpoorSeverity::SpoorSeverityInfo,
            MilestoneSeverity::MilestoneSeverityCaution => SpoorSeverity::SpoorSeverityCaution,
            MilestoneSeverity::MilestoneSeverityFault => SpoorSeverity::SpoorSeverityFault,
        };
        self.milestone_entrance_supply.spoor_port.spoor_record(
            spoor_severity,
            milestone_summary,
            milestone_detail,
        );
    }
}

fn milestone_order_run(
    milestone_entrance: &MilestoneEntrance,
    milestone_order: MilestoneOrder,
    milestone_cancellation: Arc<AtomicBool>,
) -> Option<MilestoneReport> {
    if milestone_cancellation.load(Ordering::SeqCst) {
        return None;
    }
    match milestone_order {
        MilestoneOrder::MilestoneProbeOrder {
            milestone_order_path,
            milestone_order_duration,
        } => milestone_probe_run(
            milestone_entrance,
            &milestone_order_path,
            milestone_order_duration,
            &milestone_cancellation,
        ),
        MilestoneOrder::MilestoneSpanOrder(milestone_span_order) => milestone_span_run(
            milestone_entrance,
            milestone_span_order,
            &milestone_cancellation,
        ),
        MilestoneOrder::MilestoneSaveOrder {
            milestone_order_stamp,
            milestone_order_bundle,
        } => milestone_save_run(
            milestone_entrance,
            &milestone_order_stamp,
            &milestone_order_bundle,
            &milestone_cancellation,
        ),
    }
}

fn milestone_probe_run(
    milestone_entrance: &MilestoneEntrance,
    milestone_path: &str,
    milestone_duration: u64,
    milestone_cancellation: &AtomicBool,
) -> Option<MilestoneReport> {
    let milestone_store = milestone_entrance
        .milestone_entrance_supply
        .cache_store_port
        .as_ref();
    let milestone_notice_stamp = milestone_store
        .cache_stamp_read(milestone_path, milestone_duration)
        .map(milestone_stamp_convert);
    if milestone_cancellation.load(Ordering::SeqCst) {
        return None;
    }
    let milestone_notice_bundle = match &milestone_notice_stamp {
        Ok(milestone_stamp) => milestone_store
            .cache_bundle_read(&milestone_stamp_build(milestone_stamp))
            .map(|milestone_bundle| milestone_bundle.map(milestone_bundle_convert))
            .map_err(milestone_failure_format),
        Err(_) => Ok(None),
    };
    if milestone_cancellation.load(Ordering::SeqCst) {
        return None;
    }
    Some(MilestoneReport::MilestoneProbeNotice {
        milestone_notice_stamp,
        milestone_notice_bundle,
    })
}

fn milestone_span_run(
    milestone_entrance: &MilestoneEntrance,
    milestone_order: MilestoneSpanOrder,
    milestone_cancellation: &AtomicBool,
) -> Option<MilestoneReport> {
    let milestone_source = NotarySource {
        notary_source_path: milestone_order.milestone_order_path,
    };
    let milestone_origin = milestone_nanosecond_format(milestone_order.milestone_order_head);
    let milestone_end = milestone_nanosecond_format(milestone_order.milestone_order_tail);
    let milestone_container_origin = milestone_order.milestone_order_origin.unwrap_or(0);
    let milestone_notice_reply = milestone_entrance
        .milestone_entrance_supply
        .notary_anchor_port
        .notary_span_scan(
            &milestone_order.milestone_order_probe,
            milestone_source,
            milestone_origin,
            milestone_end,
            milestone_container_origin,
            &|| milestone_cancellation.load(Ordering::SeqCst),
        )
        .map(milestone_reply_convert)
        .map_err(milestone_refusal_convert);
    if !matches!(
        milestone_notice_reply,
        Err(MilestoneRefusal::MilestoneRefusalCleanup { .. })
    ) && (milestone_cancellation.load(Ordering::SeqCst)
        || matches!(
            milestone_notice_reply,
            Err(MilestoneRefusal::MilestoneRefusalCancellation)
        ))
    {
        return None;
    }
    Some(MilestoneReport::MilestoneSpanNotice {
        milestone_notice_index: milestone_order.milestone_order_index,
        milestone_notice_reply,
    })
}

fn milestone_save_run(
    milestone_entrance: &MilestoneEntrance,
    milestone_stamp: &MilestoneStamp,
    milestone_bundle: &MilestoneBundle,
    milestone_cancellation: &AtomicBool,
) -> Option<MilestoneReport> {
    let milestone_notice_result = milestone_entrance
        .milestone_entrance_supply
        .cache_store_port
        .cache_bundle_save(
            &milestone_stamp_build(milestone_stamp),
            &milestone_bundle_build(milestone_bundle),
        )
        .map(|()| true)
        .map_err(milestone_failure_format);
    if milestone_cancellation.load(Ordering::SeqCst) {
        return None;
    }
    Some(MilestoneReport::MilestoneSaveNotice {
        milestone_notice_result,
    })
}

fn milestone_nanosecond_format(milestone_milliseconds: u64) -> i64 {
    i64::try_from(milestone_milliseconds.saturating_mul(MILESTONE_NANOSECOND_FACTOR))
        .unwrap_or(i64::MAX)
}

fn milestone_millisecond_parse(milestone_nanoseconds: i64) -> Option<u64> {
    if milestone_nanoseconds < 0 {
        return None;
    }
    (milestone_nanoseconds as u64)
        .saturating_add(MILESTONE_NANOSECOND_ROUNDING)
        .checked_div(MILESTONE_NANOSECOND_FACTOR)
}

fn milestone_reply_convert(milestone_reading: NotarySpanReading) -> MilestoneSpanReply {
    let milestone_reply_anchors = milestone_reading
        .notary_span_anchors
        .into_iter()
        .filter_map(|milestone_anchor| {
            milestone_millisecond_parse(milestone_anchor.notary_anchor_presentation)
        })
        .collect();
    MilestoneSpanReply {
        milestone_reply_anchors,
        milestone_reply_packets: milestone_reading.notary_span_packets,
        milestone_reply_keyframes: milestone_reading.notary_span_keyframes,
    }
}

fn milestone_refusal_convert(milestone_refusal: NotaryRefusal) -> MilestoneRefusal {
    match milestone_refusal {
        NotaryRefusal::NotaryRefusalCancellation(_) => {
            MilestoneRefusal::MilestoneRefusalCancellation
        }
        NotaryRefusal::NotaryRefusalTimeout(milestone_diagnostic) => {
            MilestoneRefusal::MilestoneRefusalTimeout(milestone_diagnostic.notary_diagnostic_detail)
        }
        NotaryRefusal::NotaryRefusalUnavailability(milestone_diagnostic) => {
            MilestoneRefusal::MilestoneRefusalUnavailability(
                milestone_diagnostic.notary_diagnostic_detail,
            )
        }
        NotaryRefusal::NotaryRefusalInvocation(milestone_diagnostic)
        | NotaryRefusal::NotaryRefusalMedia(milestone_diagnostic)
        | NotaryRefusal::NotaryRefusalResponse(milestone_diagnostic)
        | NotaryRefusal::NotaryRefusalLimit(milestone_diagnostic) => {
            MilestoneRefusal::MilestoneRefusalFailure(milestone_diagnostic.notary_diagnostic_detail)
        }
        NotaryRefusal::NotaryRefusalCleanup(milestone_cleanup) => {
            MilestoneRefusal::MilestoneRefusalCleanup {
                milestone_cleanup_initiator: Box::new(milestone_refusal_convert(
                    *milestone_cleanup.notary_cleanup_initiator,
                )),
                milestone_cleanup_detail: milestone_cleanup
                    .notary_cleanup_diagnostic
                    .notary_diagnostic_detail,
            }
        }
    }
}

fn milestone_stamp_convert(cache_stamp: CacheStamp) -> MilestoneStamp {
    MilestoneStamp {
        milestone_stamp_path: cache_stamp.cache_stamp_path,
        milestone_stamp_size: cache_stamp.cache_stamp_size,
        milestone_stamp_time: cache_stamp.cache_stamp_time,
        milestone_stamp_duration: cache_stamp.cache_stamp_duration,
    }
}

fn milestone_stamp_build(milestone_stamp: &MilestoneStamp) -> CacheStamp {
    CacheStamp {
        cache_stamp_path: milestone_stamp.milestone_stamp_path.clone(),
        cache_stamp_size: milestone_stamp.milestone_stamp_size,
        cache_stamp_time: milestone_stamp.milestone_stamp_time,
        cache_stamp_duration: milestone_stamp.milestone_stamp_duration,
    }
}

fn milestone_bundle_convert(cache_bundle: CacheBundle) -> MilestoneBundle {
    MilestoneBundle {
        milestone_bundle_anchors: cache_bundle.cache_bundle_anchor,
        milestone_bundle_spans: cache_bundle.cache_bundle_span,
        milestone_bundle_grid: cache_bundle.cache_bundle_grid,
    }
}

fn milestone_bundle_build(milestone_bundle: &MilestoneBundle) -> CacheBundle {
    CacheBundle {
        cache_bundle_anchor: milestone_bundle.milestone_bundle_anchors.clone(),
        cache_bundle_span: milestone_bundle.milestone_bundle_spans.clone(),
        cache_bundle_grid: milestone_bundle.milestone_bundle_grid,
    }
}

fn milestone_failure_format(cache_failure: CacheFailure) -> String {
    match cache_failure {
        CacheFailure::CachePathFailure(milestone_detail)
        | CacheFailure::CacheStorageFailure(milestone_detail) => milestone_detail,
        CacheFailure::CacheInvalidFailure => String::from("milestone cache bundle is invalid"),
        CacheFailure::CacheCorruptFailure => String::from("milestone cache bundle is corrupt"),
    }
}
