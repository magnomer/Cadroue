pub mod contract;

use alloc::{string::String, sync::Arc, vec::Vec};
use core::sync::atomic::{AtomicBool, Ordering};

use cadroue_domain::cache::contract::{CacheFailure, CachePeak};
use cadroue_domain::seismograph::contract::{
    SeismographOrder as DomainOrder, SeismographReading as DomainReading,
    SeismographRefusal as DomainRefusal,
};
use cadroue_domain::spoor::contract::SpoorSeverity;
use cadroue_domain::supply::DomainSupply;

use crate::marshal::MarshalEntrance;
use crate::marshal::contract::{MarshalContract as _, MarshalStatus, MarshalToken, MarshalWake};

use self::contract::{
    SeismographContract, SeismographOrder, SeismographReading, SeismographRefusal,
    SeismographReport, SeismographSeverity,
};

#[derive(Clone)]
pub struct SeismographEntrance {
    seismograph_entrance_supply: Arc<DomainSupply>,
    marshal_entrance: MarshalEntrance,
}

impl SeismographEntrance {
    pub(crate) fn seismograph_entrance_create(domain_supply: Arc<DomainSupply>) -> Self {
        let marshal_entrance = MarshalEntrance::marshal_entrance_create(Arc::clone(&domain_supply));
        SeismographEntrance {
            seismograph_entrance_supply: domain_supply,
            marshal_entrance,
        }
    }
}

impl SeismographContract for SeismographEntrance {
    fn seismograph_work_start(
        &self,
        seismograph_order: SeismographOrder,
        seismograph_wake: Option<MarshalWake<SeismographReport>>,
    ) -> Result<MarshalToken, String> {
        let seismograph_entrance = self.clone();
        let seismograph_cancellation = Arc::new(AtomicBool::new(false));
        self.marshal_entrance.marshal_task_start(
            seismograph_cancellation,
            move |seismograph_flag| {
                seismograph_order_run(&seismograph_entrance, seismograph_order, seismograph_flag)
            },
            seismograph_wake,
        )
    }

    fn seismograph_work_cancel(&self, seismograph_token: MarshalToken) -> MarshalStatus {
        self.marshal_entrance.marshal_task_cancel(seismograph_token)
    }

    fn seismograph_work_clear(&self, seismograph_token: MarshalToken) -> MarshalStatus {
        self.marshal_entrance.marshal_task_clear(seismograph_token)
    }

    fn seismograph_drain_run(
        &self,
        seismograph_token_list: &[MarshalToken],
        seismograph_timeout: u64,
    ) -> Vec<MarshalStatus> {
        self.marshal_entrance
            .marshal_drain_run(seismograph_token_list, seismograph_timeout)
    }

    fn seismograph_leaf_read(&self, seismograph_path: &str) -> String {
        match self
            .seismograph_entrance_supply
            .nomenclator_path_port
            .nomenclator_path_split(seismograph_path)
        {
            Some((_, seismograph_leaf)) => String::from(seismograph_leaf),
            None => String::from(seismograph_path),
        }
    }

    fn seismograph_notice_record(
        &self,
        seismograph_severity: SeismographSeverity,
        seismograph_summary: &str,
        seismograph_detail: Option<&str>,
    ) {
        let spoor_severity = match seismograph_severity {
            SeismographSeverity::SeismographSeverityInfo => SpoorSeverity::SpoorSeverityInfo,
            SeismographSeverity::SeismographSeverityCaution => SpoorSeverity::SpoorSeverityCaution,
            SeismographSeverity::SeismographSeverityFault => SpoorSeverity::SpoorSeverityFault,
        };
        self.seismograph_entrance_supply.spoor_port.spoor_record(
            spoor_severity,
            seismograph_summary,
            seismograph_detail,
        );
    }
}

fn seismograph_reading_convert(seismograph_reading: DomainReading) -> SeismographReading {
    SeismographReading {
        seismograph_reading_peak: seismograph_reading.seismograph_reading_peak,
        seismograph_reading_duration: seismograph_reading.seismograph_reading_duration,
    }
}

fn seismograph_refusal_convert(seismograph_refusal: DomainRefusal) -> SeismographRefusal {
    match seismograph_refusal {
        DomainRefusal::SeismographRefusalCancellation => {
            SeismographRefusal::SeismographRefusalCancellation
        }
        DomainRefusal::SeismographRefusalRange(seismograph_detail) => {
            SeismographRefusal::SeismographRefusalRange(seismograph_detail)
        }
        DomainRefusal::SeismographRefusalFailure(seismograph_detail) => {
            SeismographRefusal::SeismographRefusalFailure(seismograph_detail)
        }
    }
}

fn seismograph_failure_format(seismograph_failure: CacheFailure) -> String {
    match seismograph_failure {
        CacheFailure::CachePathFailure(seismograph_detail)
        | CacheFailure::CacheStorageFailure(seismograph_detail) => seismograph_detail,
        CacheFailure::CacheInvalidFailure => String::from("waveform cache peak is invalid"),
        CacheFailure::CacheCorruptFailure => String::from("waveform cache peak is corrupt"),
    }
}

fn seismograph_order_run(
    seismograph_entrance: &SeismographEntrance,
    seismograph_order: SeismographOrder,
    seismograph_cancellation: Arc<AtomicBool>,
) -> Option<SeismographReport> {
    if seismograph_cancellation.load(Ordering::SeqCst) {
        return None;
    }
    let seismograph_stamp = if seismograph_order.seismograph_order_graph.is_none() {
        seismograph_entrance
            .seismograph_entrance_supply
            .cache_store_port
            .cache_stamp_read(
                &seismograph_order.seismograph_order_path,
                seismograph_order.seismograph_order_duration,
            )
            .ok()
    } else {
        None
    };
    if let Some(seismograph_stamp) = &seismograph_stamp
        && let Ok(Some(seismograph_peak)) = seismograph_entrance
            .seismograph_entrance_supply
            .cache_store_port
            .cache_peak_read(seismograph_stamp)
        && !seismograph_peak.cache_peak_value.is_empty()
    {
        if seismograph_cancellation.load(Ordering::SeqCst) {
            return None;
        }
        return Some(SeismographReport::SeismographStoredNotice {
            seismograph_notice_peaks: seismograph_peak.cache_peak_value,
        });
    }
    if seismograph_cancellation.load(Ordering::SeqCst) {
        return None;
    }
    let seismograph_inner_order = DomainOrder {
        seismograph_order_path: seismograph_order.seismograph_order_path,
        seismograph_order_duration: seismograph_order.seismograph_order_duration,
        seismograph_order_graph: seismograph_order.seismograph_order_graph,
        seismograph_order_folder: seismograph_order.seismograph_order_folder,
        seismograph_order_level: seismograph_order.seismograph_order_level,
    };
    let seismograph_notice_reply = seismograph_entrance
        .seismograph_entrance_supply
        .seismograph_audio_port
        .seismograph_audio_read(&seismograph_inner_order, &seismograph_cancellation)
        .map(seismograph_reading_convert)
        .map_err(seismograph_refusal_convert);
    if seismograph_cancellation.load(Ordering::SeqCst)
        || matches!(
            seismograph_notice_reply,
            Err(SeismographRefusal::SeismographRefusalCancellation)
        )
    {
        return None;
    }
    let seismograph_save_failure = match (&seismograph_notice_reply, &seismograph_stamp) {
        (Ok(seismograph_reading), Some(seismograph_stamp)) => seismograph_entrance
            .seismograph_entrance_supply
            .cache_store_port
            .cache_peak_save(
                seismograph_stamp,
                &CachePeak {
                    cache_peak_value: seismograph_reading.seismograph_reading_peak.clone(),
                    cache_peak_millisecond: seismograph_reading.seismograph_reading_duration,
                },
            )
            .err()
            .map(seismograph_failure_format),
        _ => None,
    };
    Some(SeismographReport::SeismographScanNotice {
        seismograph_notice_reply,
        seismograph_save_failure,
    })
}
