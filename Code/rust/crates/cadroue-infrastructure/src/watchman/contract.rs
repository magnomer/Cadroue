use alloc::sync::Arc;

use crate::courier::contract::CourierStreamPort;
use crate::wicket::contract::WicketPort;

pub trait WatchmanContract: Sized {
    fn watchman_entrance_create(
        watchman_runner: Arc<dyn CourierStreamPort>,
        watchman_gate: Arc<dyn WicketPort>,
    ) -> Self;
}
