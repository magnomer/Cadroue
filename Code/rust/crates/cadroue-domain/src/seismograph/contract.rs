use alloc::{string::String, vec::Vec};
use core::sync::atomic::AtomicBool;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SeismographOrder {
    pub seismograph_order_path: String,
    pub seismograph_order_duration: u64,
    pub seismograph_order_graph: Option<String>,
    pub seismograph_order_folder: String,
    pub seismograph_order_level: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SeismographReading {
    pub seismograph_reading_peak: Vec<u8>,
    pub seismograph_reading_duration: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SeismographRefusal {
    SeismographRefusalCancellation,
    SeismographRefusalRange(String),
    SeismographRefusalFailure(String),
}

pub trait SeismographAudioPort: Send + Sync {
    fn seismograph_audio_read(
        &self,
        seismograph_order: &SeismographOrder,
        seismograph_cancellation: &AtomicBool,
    ) -> Result<SeismographReading, SeismographRefusal>;
}

pub trait SeismographContract {
    fn seismograph_order_check(
        seismograph_order: &SeismographOrder,
    ) -> Result<(), SeismographRefusal>;
}
