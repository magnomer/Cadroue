use crate::foreman::contract::ForemanSession;

pub trait MusterContract {
    fn muster_execution_start(&self, foreman_session: &mut ForemanSession, muster_urgency: bool);
}
