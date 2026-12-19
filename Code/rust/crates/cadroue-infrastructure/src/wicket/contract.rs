use alloc::vec::Vec;

pub struct WicketHold {
    pub(in crate::wicket) wicket_hold_occupancy: bool,
    pub(in crate::wicket) wicket_hold_ticket: u64,
    pub(in crate::wicket) wicket_hold_tickets: Vec<u64>,
}

pub const fn wicket_hold_create() -> WicketHold {
    WicketHold {
        wicket_hold_occupancy: false,
        wicket_hold_ticket: 0,
        wicket_hold_tickets: Vec::new(),
    }
}

pub enum WicketHoldPhase {
    WicketPhaseCompletion,
    WicketPhaseSignal,
    WicketPhaseTimeout(u64),
}

pub trait WicketPort: Send + Sync {
    fn wicket_pause(&self, wicket_pause_milliseconds: u64);

    fn wicket_hold_run(&self, wicket_hold_work: &mut dyn FnMut(&mut WicketHold) -> WicketHoldPhase);
}

pub trait WicketContract: Send + Sync {
    fn wicket_work_apply<
        Port: WicketPort + ?Sized,
        Outcome,
        Refusal,
        Work: FnOnce() -> Result<Outcome, Refusal>,
        Cancellation: FnOnce() -> Refusal,
    >(
        &self,
        wicket_port: &Port,
        wicket_cancellation: &(dyn Fn() -> bool + Send + Sync),
        wicket_refusal: Cancellation,
        wicket_work: Work,
    ) -> Result<Outcome, Refusal>;
}
