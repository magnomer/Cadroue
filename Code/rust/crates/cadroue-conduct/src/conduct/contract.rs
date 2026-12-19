use alloc::sync::Arc;

use cadroue_workbench::atelier::contract::{
    AtelierCell, AtelierDeferral, AtelierGate, AtelierNoticePort, AtelierSession, AtelierWakeRelay,
};

pub type ConductStringSink = unsafe extern "system" fn(isize, *const u8, usize);
pub type ConductNoticeSink = unsafe extern "system" fn(isize, u8, *const u8, usize);
pub type ConductWakeSink = unsafe extern "system" fn(isize, isize);

pub struct ConductSession {
    pub(crate) conduct_atelier: AtelierSession,
    pub(super) conduct_cell: AtelierCell,
    pub(super) conduct_deferral: AtelierDeferral,
    pub(crate) conduct_gate: Option<Arc<AtelierGate>>,
}

pub trait ConductContract {
    fn conduct_open(
        &self,
        conduct_port: Option<Arc<dyn AtelierNoticePort>>,
        conduct_wake: Option<AtelierWakeRelay>,
    ) -> ConductSession;
}
