use alloc::boxed::Box;

pub type PicketAction = Box<dyn FnMut() + Send>;
pub type PicketHold = Box<dyn Send>;

pub trait PicketPort: Send + Sync {
    fn picket_start(&self, picket_interval: u64, picket_action: PicketAction)
    -> Option<PicketHold>;

    fn picket_revision_read(&self) -> u64;
}

pub trait PicketContract {
    fn picket_interval_check(picket_interval: u64) -> bool;
}
