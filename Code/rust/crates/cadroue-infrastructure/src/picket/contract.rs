use alloc::{boxed::Box, sync::Arc};

pub type PicketCallback = Box<dyn FnMut() + Send>;
pub type PicketGuard = Box<dyn Send>;

pub trait PicketWorldPort: Send + Sync {
    fn picket_start(
        &self,
        picket_interval: u64,
        picket_callback: PicketCallback,
    ) -> Option<PicketGuard>;

    fn picket_revision_read(&self) -> u64;
}

pub trait PicketContract: Sized {
    fn picket_entrance_create(picket_world: Arc<dyn PicketWorldPort>) -> Self;
}
