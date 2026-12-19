pub mod contract;

use alloc::string::String;

use crate::seismograph::contract::{SeismographContract, SeismographOrder, SeismographRefusal};

pub struct SeismographEntrance;

impl SeismographContract for SeismographEntrance {
    fn seismograph_order_check(
        seismograph_order: &SeismographOrder,
    ) -> Result<(), SeismographRefusal> {
        if seismograph_order.seismograph_order_path.trim().is_empty() {
            return Err(SeismographRefusal::SeismographRefusalRange(String::from(
                "seismograph source path is empty",
            )));
        }
        if seismograph_order.seismograph_order_path.contains('\0') {
            return Err(SeismographRefusal::SeismographRefusalRange(String::from(
                "seismograph source path contains a null byte",
            )));
        }
        Ok(())
    }
}
