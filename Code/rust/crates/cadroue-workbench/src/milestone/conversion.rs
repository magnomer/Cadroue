use alloc::{string::String, sync::Arc};

use cadroue_application::marshal::contract::{MarshalAnswer, MarshalWake};
use cadroue_application::milestone::contract as milestone_source;

use super::contract::{
    MilestoneBundle, MilestoneRefusal, MilestoneReport, MilestoneSeal, MilestoneSpanReply,
    MilestoneWake,
};
use super::course::MilestoneOrder;

pub(super) fn milestone_wake_build(
    milestone_wake: &Option<MilestoneWake>,
    milestone_tab: [u8; 16],
    milestone_serial: u64,
    milestone_span_index: Option<u32>,
) -> Option<MarshalWake<milestone_source::MilestoneReport>> {
    milestone_wake.as_ref().map(|milestone_wake| {
        let milestone_wake = Arc::clone(milestone_wake);
        Arc::new(move |_milestone_token, milestone_answer| {
            if let Some(milestone_report) =
                milestone_notice_convert(milestone_answer, milestone_span_index)
            {
                milestone_wake(milestone_tab, milestone_serial, milestone_report);
            }
        }) as MarshalWake<milestone_source::MilestoneReport>
    })
}

pub(super) fn milestone_severity_convert(
    milestone_severity: u8,
) -> milestone_source::MilestoneSeverity {
    match milestone_severity {
        0 => milestone_source::MilestoneSeverity::MilestoneSeverityInfo,
        1 => milestone_source::MilestoneSeverity::MilestoneSeverityCaution,
        _ => milestone_source::MilestoneSeverity::MilestoneSeverityFault,
    }
}

pub(super) fn milestone_order_convert(
    milestone_order: MilestoneOrder,
    milestone_probe: Option<String>,
) -> Result<milestone_source::MilestoneOrder, String> {
    match milestone_order {
        MilestoneOrder::MilestoneSealOrder {
            milestone_order_path,
            milestone_order_duration,
        } => Ok(milestone_source::MilestoneOrder::MilestoneProbeOrder {
            milestone_order_path,
            milestone_order_duration,
        }),
        MilestoneOrder::MilestoneSpanOrder(milestone_span) => {
            let milestone_order_probe =
                milestone_probe.ok_or_else(|| String::from("FFprobe binary is unavailable."))?;
            Ok(milestone_source::MilestoneOrder::MilestoneSpanOrder(
                milestone_source::MilestoneSpanOrder {
                    milestone_order_probe,
                    milestone_order_path: milestone_span.milestone_order_path,
                    milestone_order_origin: milestone_span.milestone_order_origin,
                    milestone_order_index: milestone_span.milestone_order_span.milestone_span_index,
                    milestone_order_head: milestone_span.milestone_order_span.milestone_span_origin,
                    milestone_order_tail: milestone_span.milestone_order_span.milestone_span_limit,
                },
            ))
        }
        MilestoneOrder::MilestoneSaveOrder {
            milestone_order_seal,
            milestone_order_bundle,
        } => Ok(milestone_source::MilestoneOrder::MilestoneSaveOrder {
            milestone_order_stamp: milestone_source::MilestoneStamp {
                milestone_stamp_path: milestone_order_seal.milestone_seal_path,
                milestone_stamp_size: milestone_order_seal.milestone_seal_size,
                milestone_stamp_time: milestone_order_seal.milestone_seal_stamp,
                milestone_stamp_duration: milestone_order_seal.milestone_seal_duration,
            },
            milestone_order_bundle: milestone_source::MilestoneBundle {
                milestone_bundle_anchors: milestone_order_bundle.milestone_bundle_anchors,
                milestone_bundle_spans: milestone_order_bundle.milestone_bundle_spans,
                milestone_bundle_grid: milestone_order_bundle.milestone_bundle_grid,
            },
        }),
    }
}

pub(super) fn milestone_notice_convert(
    milestone_answer: MarshalAnswer<milestone_source::MilestoneReport>,
    milestone_span_index: Option<u32>,
) -> Option<MilestoneReport> {
    match milestone_answer {
        MarshalAnswer::MarshalAnswerCancellation => {
            milestone_span_index.map(|milestone_notice_index| {
                MilestoneReport::MilestoneSpanNotice {
                    milestone_notice_index,
                    milestone_notice_reply: Err(MilestoneRefusal::MilestoneRefusalCancellation),
                }
            })
        }
        MarshalAnswer::MarshalAnswerPanic => Some(match milestone_span_index {
            Some(milestone_notice_index) => MilestoneReport::MilestoneSpanNotice {
                milestone_notice_index,
                milestone_notice_reply: Err(MilestoneRefusal::MilestoneRefusalFailure(
                    String::from("Keyframe worker panicked."),
                )),
            },
            None => MilestoneReport::MilestoneSaveNotice {
                milestone_save_failure: Some(String::from("Keyframe worker panicked.")),
            },
        }),
        MarshalAnswer::MarshalAnswerValue(milestone_report) => Some(match milestone_report {
            milestone_source::MilestoneReport::MilestoneProbeNotice {
                milestone_notice_stamp,
                milestone_notice_bundle,
            } => MilestoneReport::MilestoneSealNotice {
                milestone_notice_seal: milestone_notice_stamp.map(|milestone_stamp| {
                    MilestoneSeal {
                        milestone_seal_path: milestone_stamp.milestone_stamp_path,
                        milestone_seal_size: milestone_stamp.milestone_stamp_size,
                        milestone_seal_stamp: milestone_stamp.milestone_stamp_time,
                        milestone_seal_duration: milestone_stamp.milestone_stamp_duration,
                    }
                }),
                milestone_notice_bundle: milestone_notice_bundle.map(|milestone_bundle| {
                    milestone_bundle.map(|milestone_bundle| MilestoneBundle {
                        milestone_bundle_anchors: milestone_bundle.milestone_bundle_anchors,
                        milestone_bundle_spans: milestone_bundle.milestone_bundle_spans,
                        milestone_bundle_grid: milestone_bundle.milestone_bundle_grid,
                    })
                }),
            },
            milestone_source::MilestoneReport::MilestoneSpanNotice {
                milestone_notice_index,
                milestone_notice_reply,
            } => MilestoneReport::MilestoneSpanNotice {
                milestone_notice_index,
                milestone_notice_reply: milestone_notice_reply
                    .map(|milestone_reply| MilestoneSpanReply {
                        milestone_reply_anchors: milestone_reply.milestone_reply_anchors,
                        milestone_reply_packets: milestone_reply.milestone_reply_packets,
                        milestone_reply_keyframes: milestone_reply.milestone_reply_keyframes,
                    })
                    .map_err(milestone_refusal_convert),
            },
            milestone_source::MilestoneReport::MilestoneSaveNotice {
                milestone_notice_result,
            } => MilestoneReport::MilestoneSaveNotice {
                milestone_save_failure: milestone_notice_result.err(),
            },
        }),
    }
}

fn milestone_refusal_convert(
    milestone_refusal: milestone_source::MilestoneRefusal,
) -> MilestoneRefusal {
    match milestone_refusal {
        milestone_source::MilestoneRefusal::MilestoneRefusalCancellation => {
            MilestoneRefusal::MilestoneRefusalCancellation
        }
        milestone_source::MilestoneRefusal::MilestoneRefusalTimeout(milestone_detail) => {
            MilestoneRefusal::MilestoneRefusalTimeout(milestone_detail)
        }
        milestone_source::MilestoneRefusal::MilestoneRefusalUnavailability(milestone_detail)
        | milestone_source::MilestoneRefusal::MilestoneRefusalFailure(milestone_detail) => {
            MilestoneRefusal::MilestoneRefusalFailure(milestone_detail)
        }
        milestone_source::MilestoneRefusal::MilestoneRefusalCleanup {
            milestone_cleanup_detail,
            ..
        } => MilestoneRefusal::MilestoneRefusalFailure(milestone_cleanup_detail),
    }
}

pub(super) fn milestone_span_read(milestone_order: &MilestoneOrder) -> Option<u32> {
    match milestone_order {
        MilestoneOrder::MilestoneSpanOrder(milestone_span) => {
            Some(milestone_span.milestone_order_span.milestone_span_index)
        }
        _ => None,
    }
}
