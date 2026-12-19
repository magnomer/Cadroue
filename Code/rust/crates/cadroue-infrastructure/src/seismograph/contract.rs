use alloc::{string::String, sync::Arc, vec::Vec};
use core::sync::atomic::AtomicBool;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SeismographTask {
    pub seismograph_task_path: String,
    pub seismograph_task_duration: u64,
    pub seismograph_task_graph: Option<String>,
    pub seismograph_task_folder: String,
    pub seismograph_task_level: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SeismographOutput {
    pub seismograph_output_peak: Vec<u8>,
    pub seismograph_output_duration: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SeismographFault {
    SeismographFaultCancellation,
    SeismographFaultRange(String),
    SeismographFaultFailure(String),
}

pub trait SeismographWorldPort: Send + Sync {
    fn seismograph_audio_read(
        &self,
        seismograph_task: &SeismographTask,
        seismograph_cancellation: &AtomicBool,
    ) -> Result<SeismographOutput, SeismographFault>;
}

pub trait SeismographContract: Sized {
    fn seismograph_entrance_create(seismograph_world: Arc<dyn SeismographWorldPort>) -> Self;
}
