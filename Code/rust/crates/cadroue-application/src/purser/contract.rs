use alloc::{string::String, vec::Vec};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PurserRelayEntry {
    pub purser_relay_work: [u8; 16],
    pub purser_relay_batch: [u8; 16],
    pub purser_relay_tab: [u8; 16],
    pub purser_relay_target: [u8; 16],
    pub purser_relay_pid: i32,
    pub purser_relay_stamp: i64,
    pub purser_relay_source: Vec<String>,
    pub purser_relay_output: String,
    pub purser_relay_completion: bool,
    pub purser_relay_ending: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PurserRelayStatus {
    pub purser_status_absence: bool,
    pub purser_status_existence: bool,
}

pub trait PurserContract {
    fn purser_relay_check(&self, purser_entries: &[PurserRelayEntry]) -> Vec<PurserRelayStatus>;
}
