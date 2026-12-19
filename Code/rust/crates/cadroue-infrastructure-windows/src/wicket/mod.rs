use std::sync::{Condvar, Mutex, PoisonError};
use std::time::Duration;

use cadroue_infrastructure::wicket::contract::{
    WicketHold, WicketHoldPhase, WicketPort, wicket_hold_create,
};

static WICKET_HOLD: Mutex<WicketHold> = Mutex::new(wicket_hold_create());
static WICKET_WAKE: Condvar = Condvar::new();

pub struct WicketEntrance;

impl WicketPort for WicketEntrance {
    fn wicket_pause(&self, wicket_pause_milliseconds: u64) {
        std::thread::sleep(Duration::from_millis(wicket_pause_milliseconds));
    }

    fn wicket_hold_run(
        &self,
        wicket_hold_work: &mut dyn FnMut(&mut WicketHold) -> WicketHoldPhase,
    ) {
        let mut wicket_hold = WICKET_HOLD.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            match wicket_hold_work(&mut wicket_hold) {
                WicketHoldPhase::WicketPhaseCompletion => break,
                WicketHoldPhase::WicketPhaseSignal => {
                    WICKET_WAKE.notify_all();
                    break;
                }
                WicketHoldPhase::WicketPhaseTimeout(wicket_wait_milliseconds) => {
                    let (wicket_guard, _wicket_timeout) = WICKET_WAKE
                        .wait_timeout(wicket_hold, Duration::from_millis(wicket_wait_milliseconds))
                        .unwrap_or_else(PoisonError::into_inner);
                    wicket_hold = wicket_guard;
                }
            }
        }
    }
}
