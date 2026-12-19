pub mod contract;

use alloc::sync::Arc;
use core::sync::atomic::{AtomicBool, Ordering};

use cadroue_domain::seismograph::contract::{
    SeismographAudioPort, SeismographContract as _, SeismographOrder, SeismographReading,
    SeismographRefusal,
};

use crate::seismograph::contract::{
    SeismographContract, SeismographFault, SeismographOutput, SeismographTask, SeismographWorldPort,
};

pub struct SeismographEntrance {
    seismograph_entrance_world: Arc<dyn SeismographWorldPort>,
}

impl SeismographContract for SeismographEntrance {
    fn seismograph_entrance_create(seismograph_world: Arc<dyn SeismographWorldPort>) -> Self {
        SeismographEntrance {
            seismograph_entrance_world: seismograph_world,
        }
    }
}

impl SeismographAudioPort for SeismographEntrance {
    fn seismograph_audio_read(
        &self,
        seismograph_order: &SeismographOrder,
        seismograph_cancellation: &AtomicBool,
    ) -> Result<SeismographReading, SeismographRefusal> {
        if seismograph_cancellation.load(Ordering::Relaxed) {
            return Err(SeismographRefusal::SeismographRefusalCancellation);
        }
        cadroue_domain::seismograph::SeismographEntrance::seismograph_order_check(
            seismograph_order,
        )?;
        let seismograph_task = SeismographTask {
            seismograph_task_path: seismograph_order.seismograph_order_path.clone(),
            seismograph_task_duration: seismograph_order.seismograph_order_duration,
            seismograph_task_graph: seismograph_order.seismograph_order_graph.clone(),
            seismograph_task_folder: seismograph_order.seismograph_order_folder.clone(),
            seismograph_task_level: seismograph_order.seismograph_order_level.clone(),
        };
        self.seismograph_entrance_world
            .seismograph_audio_read(&seismograph_task, seismograph_cancellation)
            .map(seismograph_reading_convert)
            .map_err(seismograph_refusal_convert)
    }
}

fn seismograph_reading_convert(seismograph_output: SeismographOutput) -> SeismographReading {
    SeismographReading {
        seismograph_reading_peak: seismograph_output.seismograph_output_peak,
        seismograph_reading_duration: seismograph_output.seismograph_output_duration,
    }
}

fn seismograph_refusal_convert(seismograph_fault: SeismographFault) -> SeismographRefusal {
    match seismograph_fault {
        SeismographFault::SeismographFaultCancellation => {
            SeismographRefusal::SeismographRefusalCancellation
        }
        SeismographFault::SeismographFaultRange(seismograph_detail) => {
            SeismographRefusal::SeismographRefusalRange(seismograph_detail)
        }
        SeismographFault::SeismographFaultFailure(seismograph_detail) => {
            SeismographRefusal::SeismographRefusalFailure(seismograph_detail)
        }
    }
}
