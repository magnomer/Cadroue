pub mod contract;

use crate::wicket::contract::{WicketContract, WicketHold, WicketHoldPhase, WicketPort};

const WICKET_YIELD_SPAN: u64 = 1;
const WICKET_POLL_SPAN: u64 = 10;

pub struct WicketEntrance;

impl WicketContract for WicketEntrance {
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
    ) -> Result<Outcome, Refusal> {
        if wicket_cancellation() {
            return Err(wicket_refusal());
        }
        let mut wicket_yield_milliseconds = None;
        wicket_port.wicket_hold_run(&mut |wicket_hold| {
            wicket_yield_milliseconds =
                (!wicket_hold.wicket_hold_tickets.is_empty()).then_some(WICKET_YIELD_SPAN);
            WicketHoldPhase::WicketPhaseCompletion
        });
        if let Some(wicket_yield_milliseconds) = wicket_yield_milliseconds {
            wicket_port.wicket_pause(wicket_yield_milliseconds);
        }
        if wicket_cancellation() {
            return Err(wicket_refusal());
        }
        let mut wicket_ticket = None;
        let mut wicket_slot = None;
        let mut wicket_cancellation_flag = false;
        wicket_port.wicket_hold_run(&mut |wicket_hold| {
            if wicket_cancellation() {
                wicket_cancellation_flag = true;
            }
            let wicket_phase =
                wicket_slot_claim(wicket_hold, wicket_cancellation_flag, &mut wicket_ticket);
            if matches!(wicket_phase, WicketHoldPhase::WicketPhaseCompletion) {
                wicket_slot = Some(WicketSlotGuard { wicket_port });
            }
            wicket_phase
        });
        match wicket_slot {
            Some(_wicket_slot) => wicket_work(),
            None => Err(wicket_refusal()),
        }
    }
}

fn wicket_slot_claim(
    wicket_hold: &mut WicketHold,
    wicket_cancellation_flag: bool,
    wicket_ticket: &mut Option<u64>,
) -> WicketHoldPhase {
    let wicket_ticket = *wicket_ticket.get_or_insert_with(|| {
        let wicket_ticket = wicket_hold.wicket_hold_ticket;
        wicket_hold.wicket_hold_ticket += 1;
        wicket_hold.wicket_hold_tickets.push(wicket_ticket);
        wicket_ticket
    });
    if wicket_cancellation_flag {
        wicket_hold
            .wicket_hold_tickets
            .retain(|wicket_pending_ticket| *wicket_pending_ticket != wicket_ticket);
        return WicketHoldPhase::WicketPhaseSignal;
    }
    if !wicket_hold.wicket_hold_occupancy
        && wicket_hold.wicket_hold_tickets.first() == Some(&wicket_ticket)
    {
        wicket_hold.wicket_hold_tickets.remove(0);
        wicket_hold.wicket_hold_occupancy = true;
        return WicketHoldPhase::WicketPhaseCompletion;
    }
    WicketHoldPhase::WicketPhaseTimeout(WICKET_POLL_SPAN)
}

struct WicketSlotGuard<'port, Port: WicketPort + ?Sized> {
    wicket_port: &'port Port,
}

impl<Port: WicketPort + ?Sized> Drop for WicketSlotGuard<'_, Port> {
    fn drop(&mut self) {
        self.wicket_port.wicket_hold_run(&mut |wicket_hold| {
            wicket_hold.wicket_hold_occupancy = false;
            WicketHoldPhase::WicketPhaseSignal
        });
    }
}
