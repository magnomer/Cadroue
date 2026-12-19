use alloc::sync::Arc;

use cadroue_domain::notary::contract::NotaryAcquisitionPort;

use crate::courier::contract::CourierStreamPort;
use crate::wicket::contract::WicketPort;

pub trait CheckupContract: Sized {
    fn checkup_entrance_create(
        checkup_runner: Arc<dyn CourierStreamPort>,
        checkup_probe: Arc<dyn NotaryAcquisitionPort>,
        checkup_gate: Arc<dyn WicketPort>,
    ) -> Self;
}
